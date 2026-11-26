# Terver

A **very cool** terminal-based Minecraft server hosting manager built with Rust. Manage multiple servers with style!

## Features

- 🎮 **Multiple Server Support** - Run vanilla, Paper, Spigot, Purpur, Fabric, Forge, Quilt, NeoForge, Mohist, Arclight
- 📦 **All Versions** - Automatic version fetching from official APIs
- 🎨 **Beautiful Themes** - 8 built-in themes (Tokyo Night, Catppuccin, Dracula, Nord, Solarized, Gruvbox, Rosé Pine, Everforest)
- ⌨️ **Keyboard-Driven** - Full control with intuitive shortcuts (Alt+1-9 for tabs)
- 📁 **Terminal File Browser** - Browse and select directories/files without leaving the terminal
- 🔌 **Mod/Plugin Management** - Install, update, enable/disable mods and plugins
- 🌍 **World Management** - Create, backup, restore, and switch worlds
- 💾 **Backups** - Automatic and manual backups with compression
- 📊 **Real-time Monitoring** - Live console, TPS, memory, CPU usage
- ⚙️ **Full Configuration** - Edit all server.properties settings in the TUI
- 🔔 **Notifications** - Beautiful toast notifications for events

## Screenshots

*Coming soon...*

## Installation

### Pre-built Binaries

Download from [Releases](https://github.com/nypryt/Terver/releases)

### From Source

```bash
git clone https://github.com/nypryt/Terver
cd Terver
cargo build --release
```

The binary will be at `target/release/terver` (or `terver.exe` on Windows).

## Quick Start

1. Run `terver` - starts the TUI
2. Press `Ctrl+N` to create a new server
3. Follow the wizard: name → type → version → directory → icon → config → confirm
4. Press `Ctrl+S` to start the server
5. Press `Ctrl+L` to view console logs

## Keyboard Shortcuts

### Navigation
| Key | Action |
|-----|--------|
| `Tab` / `Shift+Tab` | Next/Previous panel |
| `Ctrl+Left/Right` | Previous/Next panel |
| `Alt+1-9` | Switch to tab 1-9 |
| `Ctrl+Up/Down` | Previous/Next server |

### Server Control
| Key | Action |
|-----|--------|
| `Ctrl+S` | Start server |
| `Ctrl+X` | Stop server |
| `Ctrl+R` | Restart server |
| `Ctrl+K` | Kill server |

### Server Management
| Key | Action |
|-----|--------|
| `Ctrl+N` | Create new server |
| `Ctrl+D` | Delete server |
| `Ctrl+E` | Edit server |
| `Ctrl+Shift+D` | Duplicate server |
| `Ctrl+O` | Open server directory |
| `Ctrl+L` | Open server logs |
| `Ctrl+B` | Backup server |

### Mods & Plugins
| Key | Action |
|-----|--------|
| `Ctrl+M` | Install mod |
| `Ctrl+U` | Update mods |
| `Ctrl+Shift+M` | Remove mod |

### Configuration
| Key | Action |
|-----|--------|
| `Ctrl+,` | Edit config |
| `Ctrl+Shift+S` | Save config |

### Themes & UI
| Key | Action |
|-----|--------|
| `Ctrl+T` | Next theme |
| `Ctrl+Shift+T` | Previous theme |
| `Ctrl+F` | Open file browser |
| `Ctrl+/` | Log filter |
| `Ctrl+Shift+C` | Clear logs |
| `F5` | Refresh |
| `/` | Search |
| `Ctrl+P` | Command palette |

### File Browser
| Key | Action |
|-----|--------|
| `↑/↓` | Navigate |
| `Enter` | Enter directory / Select file |
| `Backspace` | Go to parent directory |
| `Space` | Select file |
| `Esc` | Close file browser |

### General
| Key | Action |
|-----|--------|
| `F1` / `Ctrl+H` | Toggle help |
| `Ctrl+Q` | Quit |

## Tabs (Alt+1-9)

1. **Servers** - Server list and details
2. **Details** - Detailed server configuration
3. **Console** - Live server console output
4. **Mods** - Mod management (for modded servers)
5. **Plugins** - Plugin management (for plugin servers)
6. **Worlds** - World management
7. **Backups** - Backup management
8. **Settings** - Global configuration
9. **Help** - Keyboard shortcuts reference

## Supported Server Types

| Type | Plugins | Mods | Description |
|------|---------|------|-------------|
| Vanilla | ❌ | ❌ | Official Mojang server |
| Paper | ✅ | ❌ | High-performance Spigot fork |
| Spigot | ✅ | ❌ | Classic plugin server |
| Purpur | ✅ | ❌ | Paper fork with more features |
| Fabric | ❌ | ✅ | Lightweight mod loader |
| Forge | ❌ | ✅ | Classic mod loader |
| Quilt | ❌ | ✅ | Fabric fork |
| NeoForge | ❌ | ✅ | Community Forge fork |
| Mohist | ✅ | ✅ | Forge + Paper hybrid |
| Arclight | ✅ | ✅ | Forge on Paper |

## Configuration

Config file: `~/.config/terver/config.toml` (Linux/macOS) or `%APPDATA%\terver\config.toml` (Windows)

Key settings:
```toml
theme = "tokyo-night"           # Theme name
servers_directory = "~/Terver/servers"
max_log_lines = 10000
auto_check_updates = true
backup.enabled = true
backup.interval_hours = 6
```

## Themes

Built-in themes:
- **Tokyo Night** (default) - Dark blue/purple
- **Catppuccin Mocha** - Warm pastels
- **Dracula** - Purple/pink dark theme
- **Nord** - Arctic blue
- **Solarized Dark** - Precision colors
- **Gruvbox** - Retro groove
- **Rosé Pine** - Natural pine aesthetic
- **Everforest** - Comfortable green

Press `Ctrl+T` / `Ctrl+Shift+T` to cycle themes.

## File Browser

Press `Ctrl+F` to open the file browser when selecting:
- Server directory
- Server icon
- Config directories
- Backup locations

Navigate with arrow keys, `Enter` to enter directories, `Space` to select, `Backspace` for parent, `Esc` to cancel.

## Building from Source

### Requirements
- Rust 1.75+
- Git

```bash
# Clone
git clone https://github.com/nypryt/Terver
cd Terver

# Build release
cargo build --release

# Run
./target/release/terver
```

### Development

```bash
# Run with debug logging
RUST_LOG=debug cargo run

# Run tests
cargo test

# Check formatting
cargo fmt --check

# Lint
cargo clippy
```

## Project Structure

```
src/
├── main.rs              # Entry point
├── core/                # Core application logic
│   ├── app.rs          # Main app state and handlers
│   ├── state.rs        # Application state
│   ├── events.rs       # Event definitions
│   └── actions.rs      # Action definitions
├── config/              # Configuration management
├── server/              # Server types and lifecycle
├── mods/                # Mod and plugin management
├── theme/               # Theme system (8 built-in themes)
├── widgets/             # Custom TUI widgets
├── utils/               # Utility functions
├── api/                 # API clients (Mojang, PaperMC, etc.)
└── ui/                  # UI rendering
```

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run `cargo fmt && cargo clippy && cargo test`
5. Submit a PR

## License

Apache-2.0 License - see [LICENSE](LICENSE) for details.

## Credits

- Built with [ratatui](https://github.com/ratatui/ratatui) and [crossterm](https://github.com/crossterm-rs/crossterm)
- Themes inspired by popular color schemes
- Version data from Mojang, PaperMC, PurpurMC, FabricMC, QuiltMC APIs

---

**Terver** - Because managing Minecraft servers should be cool! 🎮✨

<p align="center">
  <sub>Nypr copyright 2026 all rights reserved</sub>
</p>
