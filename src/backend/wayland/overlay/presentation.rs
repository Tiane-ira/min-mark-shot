//! 【截图覆盖层】【表面创建】按输出身份创建截图角色及配置缓冲，独立于事件循环与结果交接

use super::{CONFIGURE_TIMEOUT, WaylandOverlay, buffer_budget, fault_in};
use crate::backend::wayland::utils::surface::{InputRegion, Role, SurfaceData};
use smithay_client_toolkit::shell::wlr_layer::{Anchor, KeyboardInteractivity};
use std::time::Instant;

impl WaylandOverlay {
    /// 【截图覆盖层】【表面创建】按 targets 保留真实输出并等待配置，普通控制窗口仅申请面板大小，返回协议结果
    pub(super) fn present_surfaces(
        &mut self,
        targets: &[usize],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let rt = &mut self.runtime;
        let qh = rt.event_queue.handle();

        if rt.state.outputs.is_empty() {
            return Err("compositor reported no outputs".into());
        }
        let hidpi = rt.state.viewporter.is_some();
        let shell_layer = self.shell_policy.layer(false);
        let prefault = buffer_budget::size(
            targets
                .iter()
                .filter_map(|(_, &index)| rt.state.outputs.get(index)),
            hidpi,
            !self.composited_background,
            None,
        );
        let outputs_snapshot: Vec<_> = targets
            .iter()
            .filter_map(|&i| rt.state.outputs.get(i))
            .map(|o| {
                let scale = if hidpi { o.scale() } else { 1.0 };
                (
                    o.wl_output.clone().expect("Wayland overlay output"),
                    o.logical_size().unwrap_or((0, 0)),
                    scale,
                )
            })
            .collect();
        self.targets = outputs_snapshot
            .iter()
            .map(|(output, _, _)| output.clone())
            .collect();

        // 1. 【截图覆盖层】【按需共享页】普通原生帧与独立冻结背景都从零页开始，避免尚未绘制的活动缓冲占有完整物理页
        let prepare_pool = !self.composited_background && rt.state.subcompositor.is_none();
        if self.layer && prepare_pool {
            fault_in(&mut rt.state.pool, &mut self.faulted, prefault);
        }

        // for each output
        for (i, (wl_output, (w, h), scale)) in outputs_snapshot.into_iter().enumerate() {
            let (w, h) = rt.state.image_window.unwrap_or((w as u32, h as u32));

            let surface = rt.state.compositor_state.create_surface(&qh);

            // scale the surface layout if the viewporter protocol is available
            let viewport = rt
                .state
                .viewporter
                .as_ref()
                .map(|viewporter| viewporter.get_viewport(&surface, &qh, ()));

            let role = match rt.state.layer_shell.as_ref().filter(|_| self.layer) {
                Some(shell) => {
                    // 1. 【截图输入法】【浮层保留】只调整层级，不将 KDE 截图转换为普通窗口
                    let layer = shell.create_layer_surface(
                        &qh,
                        surface.clone(),
                        shell_layer,
                        Some(self.shell_policy.namespace),
                        Some(&wl_output),
                    );
                    layer.set_anchor(Anchor::all());
                    layer.set_exclusive_zone(-1);
                    layer.set_keyboard_interactivity(KeyboardInteractivity::Exclusive);
                    Role::Layer(layer)
                }
                None => {
                    if rt.state.image_window.is_some() {
                        super::image_window::create(&rt.state, &qh, surface.clone(), (w, h))
                    } else {
                        // ── creating a forced full screen window, with screenshot itself and etc ────────────────────
                        let window = rt.state.xdg_shell.create_window(
                            surface.clone(),
                            smithay_client_toolkit::shell::xdg::window::WindowDecorations::None,
                            &qh,
                        );
                        window.set_title("mini-shot");
                        window.set_app_id(crate::backend::wayland::app_identity::current(
                            "mini-shot",
                        ));
                        window.set_fullscreen(Some(&wl_output));
                        Role::Window(window)
                    }
                }
            };

            // handle fractional scaling calculations for HiDPI setups
            if let Some(frac) = rt.state.frac.as_ref() {
                rt.state.frac_scale = Some(frac.get_fractional_scale(&surface, &qh, ()));
            }

            surface.commit();

            let capture_surface = rt.state.image_window.is_none();
            let capture_logical_size = capture_surface.then_some((w.max(1), h.max(1)));
            let capture_buffer_size = (capture_surface && viewport.is_some())
                .then(|| crate::types::px_size((w.max(1), h.max(1)), scale));
            let fullscreen_output =
                (capture_surface && matches!(&role, Role::Window(_))).then_some(wl_output);
            rt.state.surfaces.insert(
                i,
                SurfaceData {
                    background: None,
                    surface,
                    viewport,
                    role,
                    shm_buffer: None,
                    spare_buffer: None,
                    buffer_history: Default::default(),
                    waiting_release: false,
                    mapped: false,
                    input: InputRegion::Full,
                    canvas_rect: None,
                    capture_logical_size,
                    capture_buffer_size,
                    fullscreen_output,
                    bootstrap_size: None,
                    bootstrap_buffer: None,
                    scroll_frame: None,
                    scroll_stamps: Default::default(),
                    width: w,
                    height: h,
                    scale,
                    frame_sent: None,
                },
            );
        }

        // IMPORTANT PART : 15 ms gain
        // when requesting memory, linux doesn't actually allocate physical ram, it just gives us an address space
        // physical allocation happens only on first write via page faults, which takes 15 ms on my machine
        // so instead of triggering page faults after receiving the screenshot, we do it
        // now while waiting for wayland configure anyways

        // we fill this memory with zeros to force physical page allocation before getting the screenshot
        // so when it arrives, pages are already mapped, giving us some speed gain
        rt.event_queue.flush()?;
        if !self.layer && prepare_pool {
            fault_in(&mut rt.state.pool, &mut self.faulted, prefault);
        }

        let deadline = Instant::now() + CONFIGURE_TIMEOUT;
        let mut bootstrap_rounds = 0u8;
        while rt.state.surfaces.values().any(|sd| sd.shm_buffer.is_none()) {
            // freezes untill configure_surface create necessary buffers in state/compositor_shm.rs
            // if we continue without waiting compositor response, app will crash
            rt.event_queue.roundtrip(&mut rt.state)?;
            if let Some(e) = rt.state.configure_error.take() {
                return Err(format!("can't allocate overlay buffer: {e}").into());
            }
            // 2. 【截图覆盖层】【窗口兜底】若合成器在透明映射引导后仍未发送全屏配置，采用当前窗口尺寸与视口缩放完成初始化
            if rt.state.surfaces.values().any(|sd| sd.shm_buffer.is_none())
                && rt
                    .state
                    .surfaces
                    .values()
                    .filter(|sd| sd.shm_buffer.is_none())
                    .all(|sd| sd.bootstrap_size.is_some())
            {
                bootstrap_rounds = bootstrap_rounds.saturating_add(1);
                if bootstrap_rounds > 2 {
                    let pending: Vec<_> = rt
                        .state
                        .surfaces
                        .values()
                        .filter(|sd| sd.shm_buffer.is_none())
                        .map(|sd| (sd.surface.clone(), sd.bootstrap_size))
                        .collect();
                    for (surface, fallback) in pending {
                        rt.state.configure_surface(&surface, fallback);
                    }
                    if let Some(e) = rt.state.configure_error.take() {
                        return Err(format!("can't allocate overlay buffer: {e}").into());
                    }
                    break;
                }
            }
            if Instant::now() > deadline {
                return Err("compositor didn't configure the overlay windows".into());
            }
        }

        Ok(())
    }
}
