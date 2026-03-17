# eversolo-tui

A terminal-based user interface for controlling Eversolo audio devices.

![Main](images/eversolo_main.png)

![Help](images/eversolo_help.png)

## Overview

eversolo-tui is a TUI (Text-based User Interface) application that allows you to control your Eversolo audio device from the command line. It provides an intuitive interface to manage audio sources, playback controls, and device settings.

This is an opiniated choice of how to control such player :)

## Features

- **Audio Source Management**: Switch between different input and output sources
- **Playback Controls**: Play/pause, next track, volume control
- **Device Management**: Power off, screen toggle, mute functionality
- **Multi-Player Support**: Switch between different audio players mode (Internal, RadioParadise)
- **Auto-discovery**: Automatically discovers Eversolo devices on your network
- **Status Information**: Shows current device state and settings

## Installation

### Prerequisites

- Rust (1.90 or later)
- Cargo (comes with Rust)

### Building from Source

```bash
# Clone the repository
git clone https://github.com/Amandrs/eversolo-tui.git
cd eversolo-tui

# Build the project
cargo build --release

# The executable will be in target/release/eversolo-tui
```

## Usage

### Basic Usage

1. Run the application to automatically discover your Eversolo device:

your audio player MUST be POWERED ON !
this saves a configuration file in `~/.local/state/eversolo-tui.env`

this "status" action is tailored for integration into waybar :)

```bash
./target/release/eversolo-tui status
```

2. Run the application

```bash
./target/release/eversolo-tui
```


### Command Line Options

```bash
# Show help
❯ eversolo-tui -h
Usage: eversolo-tui [OPTIONS] [COMMAND]

Commands:
  status
  help    Print this message or the help of the given subcommand(s)

Options:
  -d, --debug    uses RUST_LOG env variable, outputs log entries into `eversole_tui.log.YYYY-MM-DD` file
  -h, --help     Print help
  -V, --version  Print version
```

### Keyboard Controls

Once the TUI is running, you can control your device using the following keyboard shortcuts:

#### General Controls
- `q` - Quit the application
- `Ctrl+c` - Quit the application
- 'h' - Help screen for shortcuts

#### Input/Output Source Selection
- `i` - Switch input source
- `o` - Switch output source

#### Player Controls
- ` ` (space) - Play/Pause
- `n` - Next track
- `m` - Mute
- `↑` - Volume up
- `↓` - Volume down

#### Device Controls
- `p` - Switch player mode (Internal, RadioParadise)
- `w` - Power off device
- `s` - Toggle screen on/off

## How It Works

1. **Discovery**: The application automatically discovers Eversolo devices on your local network using mDNS (Bonjour/Zeroconf)
2. **Connection**: It connects to the device using HTTP API endpoints
3. **UI**: Displays real-time information about the device's current state and allows interaction through the TUI

## Configuration

### Environment File

The application stores discovered device information in `~/.local/state/eversolo-tui.env`. This file contains the IP address, port, name, and MAC address of the discovered device.

This file is overwritten *each time* you call `eversolo-tui status` command.

### Manual Device Configuration

If you want to manually configure the device without discovery, or configuration file, you can set environment variables:

```bash
export EVERSOLO_IP="192.168.1.100"
# optional as 9529 is the default port value
export EVERSOLO_PORT="9529"
./target/release/eversolo-tui
```

### mDNS Discovery Process

When you run eversolo-tui, it performs the following discovery steps:

1. Uses mDNS to search for Eversolo devices on the local network
2. If found, saves the device information to `~/.local/state/eversolo-tui.env`
3. Subsequent runs will first check *EVERSOLO_IP* env variable, taken or not from extracted this file

## Logging

The application supports detailed logging with the following options:

```bash
# Enable debug logging to file
./target/release/eversolo-tui --debug

# Use RUST_LOG environment variable for more fine-grained control
RUST_LOG=trace ./target/release/eversolo-tui --debug

# Log to a specific file with custom log levels
RUST_LOG=eversolo_tui=debug ./target/release/eversolo-tui --debug
```

The logs will be written to `eversolo_tui.log.YYYY-MM-DD` in the current working directory. The logging uses the `tracing` crate with a rolling file appender, which rotates logs daily.

## Supported Audio Players

The application supports switching between different audio players:
- Internal player (default music library)
- RadioParadise player

## Requirements

- Eversolo audio device (compatible with the Zidoo API)
- Network connectivity to the device
- Rust 1.70+ for building from source

## Troubleshooting

### Device Not Found

If the application cannot find your Eversolo device:
1. Ensure your device is powered on and connected to the network
2. Verify that mDNS is enabled on your network
3. Try running with debug logging to see more details: `./target/release/eversolo-tui --debug`

### Connection Issues

If you're having trouble with device discovery:
1. Check that the device is reachable on the network
2. Verify the device's IP address is correct
3. Ensure no firewall is blocking connections to port 9529
4. Try deleting the environment file: `rm ~/.local/state/eversolo-tui.env`
5. Run the application with *EVERSOLO_IP* and *EVERSOLO_PORT* env variables set


## Development

### Building

```bash
# Build for development
cargo build

# Build for release
cargo build --release
```

### Testing

```bash
# Run tests
cargo test
```

### Running with Debug Logging

```bash
# Enable debug logging to file
RUST_LOG=debug ./target/release/eversolo-tui --debug
```

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the (A)GPL-v3 - see the LICENSE.txt file for details.

https://www.gnu.org/licenses/gpl-3.0.txt

## Acknowledgments

- Built with Rust and TUI libraries
- Uses the Zidoo API for device communication
- Inspired by terminal-based interfaces for audio control
