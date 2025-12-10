# boomer-rs

A screen magnification tool for Linux. Rust implementation inspired by [boomer](https://github.com/tsoding/boomer).

## Features

- Real-time screen zoom with smooth animations
- Flashlight mode (spotlight effect)
- X11 and Wayland support
- Configurable via file
- Low CPU usage when idle

## Installation

### Dependencies

#### Arch Linux
```bash
sudo pacman -S mesa libxkbcommon libxkbcommon-x11 wayland
```

#### Ubuntu / Debian
```bash
sudo apt install libgl1-mesa-dev libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev
```

#### Fedora
```bash
sudo dnf install mesa-libGL-devel wayland-devel libxkbcommon-devel libxkbcommon-x11-devel
```

### Build from source

Requires [Rust](https://rustup.rs/) 1.70+

```bash
git clone https://github.com/AlphaLawless/boomer-rs.git
cd boomer-rs
cargo build --release
```

### Install

```bash
# Option 1: User install (recommended)
sudo install -Dm755 target/release/boomer /usr/local/bin/boomer

# Option 2: Via cargo
cargo install --path .
```

### Uninstall

```bash
# If installed with Option 1
sudo rm /usr/local/bin/boomer

# If installed with cargo
cargo uninstall boomer
```

## Usage

```bash
boomer              # Fullscreen mode
boomer -w           # Windowed mode
boomer -d 2         # Delay 2 seconds before capture
boomer --new-config # Generate default config file
```

## Keybindings

| Key | Action |
|-----|--------|
| `Scroll` / `+` `-` | Zoom in/out |
| `Left Mouse` + Drag | Pan around |
| `0` | Reset zoom |
| `F` | Toggle flashlight mode |
| `Ctrl + Scroll` | Adjust flashlight radius (when active) |
| `R` | Reload config |
| `Q` / `Esc` | Quit |

## Configuration

Config file is automatically created on first run.

| Location | Path |
|----------|------|
| Config file | `~/.config/boomer/config` |

### Options

```ini
# Boomer configuration
min_scale = 0.01
scroll_speed = 1.5
drag_friction = 6.0
scale_friction = 4.0
```

| Option | Description | Default |
|--------|-------------|---------|
| `min_scale` | Minimum zoom level | `0.01` |
| `scroll_speed` | Zoom speed multiplier | `1.5` |
| `drag_friction` | Pan inertia friction (higher = stops faster) | `6.0` |
| `scale_friction` | Zoom animation friction (higher = stops faster) | `4.0` |

Press `R` to reload config without restarting.

## License

MIT
