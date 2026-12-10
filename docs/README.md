# Mini Shot documentation

**English** | [简体中文](zh-CN/README.md)

These pages describe the native Rust version of Mini Shot (0.2.0).

## For users

| Document | Read it when you want to |
| --- | --- |
| [Usage](usage.md) | Take a screenshot, finish it, pin it, or use the command line |
| [Annotation tools](annotation-tools.md) | Learn what each tool does and how to edit existing annotations |
| [Shortcuts](shortcuts.md) | Look up or change a key binding |
| [Configuration](configuration.md) | Edit the configuration file or find where data is stored |
| [Desktop integration](desktop-integration.md) | Bind a key in your compositor, enable the tray icon or the global shortcut |
| [Platform support](platform-support.md) | Check what works on your desktop |

## For contributors

| Document | Content |
| --- | --- |
| [Development](development.md) | Repository layout, architecture, checks, packaging |

## Conventions

- `mini-shot` in a command means the built or installed executable. From a source checkout, use
  `./target/release/mini-shot`.
- Paths such as `~/.config/mini-shot/` are the Linux defaults. [Configuration](configuration.md)
  lists the Windows equivalents.
- Key names follow the configuration file: `Ctrl+Shift+S`, `Return`, `Escape`.
