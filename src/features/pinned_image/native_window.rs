//! 【原生贴图】【共享内容】原图独立保存，显示缩放、旋转、菜单与输出使用原生窗口契约

use crate::{
    backend::window::{
        self, WindowAction, WindowContent, WindowCursor, WindowEvent, WindowPopupAction, WindowSpec,
    },
    features::pinned_image::{
        menu::{self, PinAction},
        menu_draw::{self, Row},
        model::PinnedImage,
    },
    types::popup::{PopupEvent, PopupFrame},
};
mod actions;
mod border;
mod popup;

#[cfg(test)]
mod preference_tests;
#[cfg(test)]
mod resize_tests;

use popup::Menu;
use tiny_skia::{Pixmap, PixmapPaint, Transform};

struct Pin {
    image: PinnedImage,
    position_offset: Option<(f64, f64)>,
    initial: Option<(i32, i32)>,
    menu: Option<Menu>,
    next_menu: u64,
    fonts: cosmic_text::FontSystem,
    cache: cosmic_text::SwashCache,
    icons: crate::renderer::Icons,
    top_supported: bool,
    menu_anchor: (f32, f32),
    feedback: crate::features::pinned_image::feedback::Feedback,
    resize_observed: bool,
}

impl WindowContent for Pin {
    /// 【原生贴图】【更新期限】无参数，仅在完成提示待回收时设置期限，空闲窗口保持阻塞
    fn next_deadline(&self) -> Option<std::time::Instant> {
        self.feedback.deadline()
    }
    /// 【原生贴图】【置顶能力】按supported记录平台是否提供真实置顶
    fn stacking_supported(&mut self, supported: bool) {
        self.top_supported = supported;
    }
    /// 【原生贴图】【原始位置】无参数，返回选区交接位置，缺省交给平台居中
    fn initial_position(&self) -> Option<(i32, i32)> {
        self.initial
    }
    /// 【原生贴图】【预览尺寸】无参数，返回缩放后的逻辑尺寸，原生窗口跟随预览，原图字节保持独立
    fn preferred_size(&self) -> Option<(u32, u32)> {
        Some(self.image.size())
    }
    /// 【原生贴图】【锚点位移】取出本轮缩放的逻辑位移，消费后不在后续重绘重复移动
    fn take_position_offset(&mut self) -> Option<(f64, f64)> {
        self.position_offset.take()
    }
    /// 【原生贴图】【滚轮预览】按input纵轴缩放并保持原图锚点，返回是否重绘；菜单期间及纯横向输入不修改图像
    fn scroll(&mut self, input: window::ScrollInput) -> WindowAction {
        use crate::features::pinned_image::wheel;
        if self.menu.is_some() {
            return WindowAction::None;
        }
        let Some(factor) = wheel::factor(input.angle.1, -input.delta.1) else {
            return WindowAction::None;
        };
        let before = self.image.size();
        if !self.image.scale(self.image.zoom * factor) {
            return WindowAction::None;
        }
        let previous = self.position_offset.unwrap_or_default();
        let point = (input.position.0 - previous.0, input.position.1 - previous.1);
        let shift = wheel::offset(point, before, self.image.size());
        self.position_offset = Some((previous.0 + shift.0, previous.1 + shift.1));
        self.feedback.zoom(self.image.zoom);
        WindowAction::Redraw
    }
    /// 【原生贴图】【置顶状态】无参数，返回当前原生置顶请求
    fn always_on_top(&self) -> bool {
        self.image.always_on_top
    }
    /// 【原生贴图】【原图绘制】按canvas和scale缩放显示原图，保留原始像素用于复制与保存
    fn draw(&mut self, canvas: &mut Pixmap, scale: f32) {
        canvas.draw_pixmap(
            0,
            0,
            self.image.image.as_ref(),
            &PixmapPaint {
                quality: tiny_skia::FilterQuality::Bilinear,
                ..Default::default()
            },
            Transform::from_scale(
                canvas.width() as f32 / self.image.image.width() as f32,
                canvas.height() as f32 / self.image.image.height() as f32,
            ),
            None,
        );
        border::draw(canvas, scale, &crate::config::preferences::current().pinned);
        self.feedback
            .draw(canvas, scale, &mut self.fonts, &mut self.cache);
    }
    /// 【原生贴图】【内容输入】按event处理移动、菜单、缩放和快捷键，返回窗口动作，错误记录明确反馈
    fn event(&mut self, event: WindowEvent) -> WindowAction {
        let action = match event {
            WindowEvent::Wake => {
                return if self.feedback.expire() {
                    WindowAction::Redraw
                } else {
                    WindowAction::None
                };
            }
            WindowEvent::PointerButton {
                button: window::LEFT_BUTTON,
                pressed: true,
                ..
            } => {
                return WindowAction::Move;
            }
            WindowEvent::PointerButton {
                position,
                button: window::RIGHT_BUTTON,
                pressed: true,
            } => {
                self.menu_anchor = (position.0 as f32, position.1 as f32);
                self.open_menu();
                return WindowAction::Redraw;
            }
            WindowEvent::Key(input) => match input.key {
                Some(crate::keys::Key::Escape) => Some(PinAction::Close),
                Some(crate::keys::Key::Char('c')) if input.mods.ctrl => Some(PinAction::Copy),
                Some(crate::keys::Key::Char('s')) if input.mods.ctrl => Some(PinAction::SaveAs),
                Some(crate::keys::Key::Char('v')) if input.mods.ctrl => {
                    if let Err(error) = crate::utils::spawn_self(&["--pin-clipboard"], &[]) {
                        log::error!("【原生贴图】【剪贴板新窗口】{error}");
                    }
                    None
                }
                _ => None,
            },
            WindowEvent::Resize { size } => {
                let previous = self.image.size();
                self.image.set_size(size);
                let resized = self.resize_observed && self.image.size() != previous;
                self.resize_observed = true;
                if resized {
                    self.feedback.zoom(self.image.zoom);
                    return WindowAction::Redraw;
                }
                None
            }
            _ => None,
        };
        match action.map(|action| self.action(action)) {
            Some(Ok(action)) => action,
            Some(Err(error)) => {
                self.feedback.error(&error.to_string());
                WindowAction::Redraw
            }
            None => WindowAction::None,
        }
    }
    /// 【原生贴图】【菜单身份】无参数，返回当前菜单编号
    fn popup_id(&self) -> Option<u64> {
        self.menu_id()
    }
    /// 【原生贴图】【菜单像素】按scale返回变化后的菜单像素
    fn popup_frame(&mut self, scale: f32) -> Option<PopupFrame<'_>> {
        self.menu_frame(scale)
    }
    /// 【原生贴图】【菜单输入】按id与event处理菜单事务，返回窗口菜单动作
    fn popup_event(&mut self, id: u64, event: PopupEvent) -> WindowPopupAction {
        self.menu_event(id, event)
    }
    /// 【原生贴图】【菜单关闭】按id与action交付动作，返回窗口动作
    fn popup_closed(&mut self, id: u64, action: Option<usize>) -> WindowAction {
        self.menu_closed(id, action)
    }
    /// 【原生贴图】【移动光标】按position返回原图移动指针，菜单由独立表面处理
    fn cursor(&self, _position: (f64, f64)) -> WindowCursor {
        WindowCursor::Grab
    }
}
/// 【原生贴图】【原图入口】按bytes与density启动独立原生贴图，返回窗口结果，不初始化截图后端
pub fn run(bytes: &[u8], density: f32) -> crate::AppResult {
    run_at(bytes, density, None, None)
}
/// 【原生贴图】【定位入口】按bytes、density和position恢复选区位置，返回独立原生窗口结果
pub(crate) fn run_at(
    bytes: &[u8],
    density: f32,
    position: Option<(i32, i32)>,
    zoom: Option<f32>,
) -> crate::AppResult {
    let mut image = PinnedImage::decode(bytes, density)?;
    if let Some(zoom) = zoom
        && zoom.is_finite()
        && zoom > 0.0
        && (zoom - 1.0).abs() > f32::EPSILON
    {
        image.scale(zoom);
    }
    let spec = WindowSpec {
        title: "Pinned Mark Shot".into(),
        app_id: "mark-shot-pin".into(),
        size: image.size(),
        minimum: (24, 24),
    };
    let preferences = crate::config::preferences::current();
    let pin = Pin::new(image, position, &preferences.pinned)?;
    window::run(spec, pin)
}

impl Pin {
    /// 【原生贴图】【状态创建】按 image、position 和 preferences 恢复窗口内容及菜单默认值
    fn new(
        mut image: PinnedImage,
        position: Option<(i32, i32)>,
        preferences: &crate::config::Pinned,
    ) -> crate::AppResult<Self> {
        image.always_on_top = preferences.always_on_top;
        Ok(Self {
            image,
            position_offset: None,
            initial: position,
            menu: None,
            next_menu: 0,
            fonts: crate::fonts::ui_system::new(),
            cache: cosmic_text::SwashCache::new(),
            icons: crate::app::load_icons_cache(),
            top_supported: false,
            menu_anchor: (0.0, 0.0),
            feedback: Default::default(),
            resize_observed: false,
        })
    }
}
