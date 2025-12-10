# boomer-rs

A screen magnification tool for Linux. Rust implementation inspired by [boomer](https://github.com/tsoding/boomer).

## Features

- Real-time screen zoom with smooth animations
- Flashlight mode (spotlight effect)
- X11 and Wayland support
- Configurable via file
- Low CPU usage when idle

## Installation

```bash
cargo install --path .
```

### Dependencies

**Arch Linux:**
```bash
sudo pacman -S libx11 libxrandr
```

**Ubuntu/Debian:**
```bash
sudo apt install libx11-dev libxrandr-dev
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

Config file location: `~/.config/boomer/config`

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
| `drag_friction` | Pan inertia friction | `6.0` |
| `scale_friction` | Zoom animation friction | `4.0` |

## License

MIT
