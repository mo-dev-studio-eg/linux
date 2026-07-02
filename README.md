# Red OS

A modular desktop platform built with Rust.

## Architecture

```
┌─────────────────────────────────────┐
│         Red OS Platform                │  ← red-bin (Main executable)
│    (Shell, Apps, Plugins)           │
├─────────────────────────────────────┤
│           red-shell                │  ← Desktop Shell
├─────────────────────────────────────┤
│            red-sdk                 │  ← Application SDK
├─────────────────────────────────────┤
│           red-core                 │  ← Core Platform Library
│  (Plugins, IPC, Security, API)      │
└─────────────────────────────────────┘
            ↓
      Linux Kernel
  (DRM/KMS, Wayland, etc.)
```

## Crates

| Crate | Description |
|-------|-------------|
| `red-core` | Core platform library (plugins, IPC, security, API) |
| `red-sdk` | Application development SDK |
| `red-shell` | Desktop shell implementation |
| `red-apps/*` | Built-in applications |
| `red-bin` | Main executable |
| `red-plugins/*` | Official plugins |

## Modules

### red-core
- **plugin** - Dynamic plugin system
- **api** - Platform API layer
- **ipc** - Inter-process communication
- **security** - Permission and capability system
- **resource** - Resource management

### red-shell
- **core** - Shell management
- **decoration** - Window decorations
- **taskbar** - Taskbar/dock
- **startmenu** - Start menu
- **settings** - Settings UI
- **workspace** - Virtual workspaces
- **notification** - Notification center
- **control** - Control center
- **animation** - Animation system
- **theme** - Theming (light/dark mode)
- **systray** - System tray
- **desktop** - Desktop management
- **hotcorners** - Hot corner gestures
- **lockscreen** - Lock screen
- **config** - Configuration management

## Building

```bash
# Build all crates
cargo build

# Build release
cargo build --release

# Run the binary
cargo run --bin red
```

## Phase 1: Platform Core ✅
- Plugin System
- IPC System
- Security Module
- API Layer

## Phase 2: Shell Core ✅
- Desktop Shell Implementation
- Window Decorations
- Taskbar/Dock
- Start Menu
- Settings UI
- Workspace Manager
- Notification Center
- Control Center
- Animation System
- Theme Support (Light/Dark)
- System Tray
- Desktop Manager
- Hot Corners
- Lock Screen
- Configuration

## Phase 3: Applications ✅
- File Manager (navigation, clipboard, operations)
- Terminal Emulator (ANSI parser, PTY support)
- Text Editor (syntax highlighting, multiple modes)
- Calculator (basic, scientific modes)
- Web Browser (tabs, bookmarks, downloads)
- App Manager (lifecycle management)
- App Registry (desktop entry management)

## License

MIT OR Apache-2.0
