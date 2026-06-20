# NanoForge

[![License](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Build Status](https://img.shields.io/badge/Build-Passing-brightgreen.svg)](#)
[![Rust 1.70+](https://img.shields.io/badge/Rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![Contributions Welcome](https://img.shields.io/badge/Contributions-Welcome-brightgreen.svg)](CONTRIBUTING.md)

**NanoForge** is a modern, open-source Rust desktop application that transforms Arduino development by providing a powerful, intuitive IDE specifically designed for the **Arduino Nano 33 BLE Sense Rev2** with built-in **Edge AI capabilities**.

> Fast. Lightweight. Focused. Intelligent.

## Overview

NanoForge is engineered as a fast alternative to the Arduino IDE, emphasizing clarity, automation, and performance. Whether you're building IoT solutions, machine learning edge applications, or real-time sensor systems, NanoForge provides a complete development environment tailored for Arduino Nano 33 BLE Sense Rev2.

### Why NanoForge?

- **Purpose-Built**: Optimized specifically for Arduino Nano 33 BLE Sense Rev2
- **AI-Ready**: Integrated TinyML anomaly detection and model training
- **Fast**: Compiled Rust application with minimal resource overhead
- **Cross-Platform**: Works seamlessly on Windows, macOS, and Linux
- **Developer-Friendly**: Intuitive UI designed for embedded developers
- **Open Source**: MIT licensed, community-driven development

## Features

✨ **Code Editor**
- Monospace editor with Arduino/C++ syntax highlighting
- File open/save support with auto-save
- Integration with Arduino project structure

🔧 **Board & Serial Management**
- Auto-detection of Arduino Nano 33 BLE Sense Rev2
- Intelligent VID/PID matching for Arduino boards
- Configurable baud rates (9600-921600)
- Auto-reconnect capability with connection persistence

⚙️ **Compilation & Upload**
- Integrated Arduino CLI wrapper for seamless builds
- One-click compilation and upload
- Real-time console output with color-coded messages
- Automatic core and library installation

📊 **Real-Time Monitoring**
- Live serial monitor with configurable baud rates
- Multi-channel data visualization with interactive plots
- Rolling buffer for 1000+ sample history
- Pause/resume recording capability

🤖 **Edge AI & Anomaly Detection**
- TinyML-style feature extraction (24 statistical features)
- Baseline statistical anomaly detection model
- Model training interface for custom baselines
- Real-time anomaly scoring (0-100%)
- Deployment-ready C++ code generation

📈 **Data Logging & Analysis**
- CSV export of sensor readings with timestamps
- Feature computation and visualization
- Dataset recording for model training
- Integration with external ML workflows

## Architecture

```
┌──────────────────────────────────────────────────────────┐
│                    NanoForge Application                  │
├──────────────────────────────────────────────────────────┤
│                                                            │
│  ┌─────────────────┐  ┌──────────────────┐               │
│  │   Code Editor   │  │  Serial Monitor  │               │
│  │  + Highlighter  │  │  + Auto-Connect  │               │
│  └────────┬────────┘  └────────┬─────────┘               │
│           │                    │                          │
│  ┌────────▼──────────────────────▼─────────┐             │
│  │    Sensor Data Pipeline                  │             │
│  │  - Parse CSV values                      │             │
│  │  - Extract 24 Features (mean/std/rms)    │             │
│  │  - Real-time plotting                    │             │
│  └────────┬────────────────────┬────────────┘             │
│           │                    │                          │
│  ┌────────▼──────┐  ┌──────────▼──────┐                  │
│  │ AI/ML Engine  │  │ Data Logger     │                  │
│  │ - Baseline    │  │ - CSV export    │                  │
│  │ - Anomaly     │  │ - Timestamps    │                  │
│  │ - Scoring     │  │ - Batch data    │                  │
│  └────────┬──────┘  └─────────────────┘                  │
│           │                                               │
│  ┌────────▼─────────────────────┐                        │
│  │  Arduino CLI Integration      │                        │
│  │  - Compilation                │                        │
│  │  - Upload (DTR bootloader)    │                        │
│  │  - Core/Library installation  │                        │
│  └──────────┬────────────────────┘                        │
│             │                                              │
│  ┌──────────▼────────┐                                    │
│  │ Serial Port I/O   │                                    │
│  │ - VID/PID match   │                                    │
│  │ - Multi-threading │                                    │
│  │ - DTR handshake   │                                    │
│  └───────────────────┘                                    │
│                                                            │
└──────────────────────────────────────────────────────────┘
```

## Tech Stack

| Layer | Technology |
|-------|-----------|
| **UI Framework** | egui 0.31 (immediate-mode GUI) |
| **Plotting** | egui_plot (real-time data visualization) |
| **Serial I/O** | serialport 4.7 (cross-platform) |
| **Arduino Integration** | Arduino CLI (subprocess wrapper) |
| **File Dialog** | rfd 0.15 (native file picker) |
| **Language** | Rust 2021 Edition |
| **Build** | Cargo |
| **Platform Support** | Windows, macOS, Linux |

## Installation

### Prerequisites

1. **Rust Toolchain** (1.70 or later)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Arduino CLI** - Must be installed separately
   - **Windows**: `winget install ArduinoSA.ArduinoCLI`
   - **macOS**: `brew install arduino-cli`
   - **Linux**: `curl -fsSL https://raw.githubusercontent.com/arduino/arduino-cli/master/install.sh | sh`

3. **Platform-Specific Dependencies**
   - **Linux**: `sudo apt install libudev-dev` (for serial port enumeration)
   - **Windows/macOS**: No additional dependencies

4. **Arduino Core Installation**
   ```bash
   arduino-cli config init
   arduino-cli core update-index
   arduino-cli core install arduino:mbed_nano
   ```

### Build & Run

```bash
# Clone the repository
git clone https://github.com/nanoforge/nanoforge.git
cd nanoforge

# Release build (optimized, recommended)
cargo build --release
./target/release/nanoforge

# Development build (faster compilation)
cargo run
```

## Usage Guide

### Quick Start Workflow

1. **Launch** NanoForge
   - Application checks for Arduino CLI availability
   - Scans for connected Arduino boards

2. **Connect** Your Arduino Nano 33 BLE Sense Rev2
   - Connect via USB cable
   - Click 🔄 **Refresh** to detect (or wait for auto-detection)

3. **Create/Open** a Sketch
   - **New**: Create a new Arduino project
   - **Open**: Load an existing `.ino` file

4. **Write** Your Code
   - Use the integrated editor with syntax highlighting
   - Code is auto-saved every 5 seconds

5. **Compile & Upload**
   - **⚙ Compile**: Build firmware
   - **⬆ Upload**: Flash to board
   - **🚀 Upload & Monitor**: Upload then open serial monitor

6. **Monitor** Real-Time Data
   - View live serial output
   - See sensor readings with timestamps
   - Export data as CSV

### Advanced Features

#### AI Anomaly Detection Workflow

1. **Record Dataset**
   - Click "Record Dataset" with board sending sensor data
   - Collect 100+ samples in normal conditions
   - Stop recording

2. **Train Baseline**
   - Click "Train Baseline Model"
   - Generates statistical model (mean, std, z-score)
   - Model saved to `nanoforge_models/baseline_model.json`

3. **Real-Time Detection**
   - Load model
   - Enable "Detection"
   - Anomaly score displayed (0-100%, red when >70%)

4. **Deploy**
   - Generate deployment sketch
   - Model embedded as C array
   - Upload and deploy to production

#### Data Export

- **CSV Logging**: Automatically logs sensor data with timestamps
- **Plot Freezing**: Freeze plots for analysis
- **Feature Visualization**: View 24 extracted features
- **Score Tracking**: Monitor anomaly scores over time

## Project Structure

```
nanoforge/
├── Cargo.toml              # Project manifest
├── Cargo.lock              # Dependency lock file
├── README.md               # This file
├── LICENSE                 # MIT License
├── CONTRIBUTING.md         # Contribution guidelines
├── CODE_OF_CONDUCT.md      # Community standards
├── CHANGELOG.md            # Version history
├── .gitignore              # Git ignore rules
│
├── src/                    # Source code
│   ├── main.rs            # Entry point & app initialization
│   ├── ui.rs              # Main UI state & event loop
│   ├── editor.rs          # Code editor with syntax highlighting
│   ├── serial.rs          # Serial port management
│   ├── arduino_cli.rs     # Arduino CLI integration
│   ├── ai.rs              # ML/AI engine & feature extraction
│   ├── sensor.rs          # Sensor data parsing
│   ├── project.rs         # Project structure & file management
│   ├── plotter.rs         # Real-time plotting
│   └── logger.rs          # CSV data logging
│
├── examples/               # Example sketches
│   └── blink/
│       └── blink.ino      # Blink LED example
│
├── nanoforge_models/      # Pre-trained models
│   └── baseline_model.json # Example baseline model
│
├── docs/                   # Documentation
│   ├── architecture.md    # Detailed architecture guide
│   ├── setup.md           # Development setup
│   ├── deployment.md      # Deployment guide
│   ├── api-reference.md   # API documentation
│   ├── development-guide.md
│   └── troubleshooting.md
│
└── target/                # Build output (auto-generated)
```

## Development Setup

### Building from Source

```bash
# Clone and enter directory
git clone https://github.com/nanoforge/nanoforge.git
cd nanoforge

# Install dependencies
cargo build

# Run tests
cargo test

# Format code
cargo fmt

# Lint with clippy
cargo clippy -- -D warnings
```

### Development Workflow

1. **Code Changes**: Edit files in `src/`
2. **Test**: Run `cargo test`
3. **Format**: Run `cargo fmt`
4. **Lint**: Run `cargo clippy`
5. **Build**: Run `cargo build --release`
6. **Test Manually**: Run `cargo run` and test features

### Key Modules

| Module | Purpose |
|--------|---------|
| `main.rs` | Application entry point |
| `ui.rs` | Main application state machine |
| `editor.rs` | Syntax highlighting engine |
| `serial.rs` | Serial port communication |
| `arduino_cli.rs` | Build & upload automation |
| `ai.rs` | ML feature extraction & models |
| `project.rs` | Project structure management |

## Performance Notes

- **Memory**: ~50-80 MB base footprint
- **CPU**: Minimal overhead, efficient event loop
- **UI Rendering**: 60 FPS target with egui
- **Serial Buffering**: 1000-sample rolling buffers
- **Build Times**: ~30s incremental, ~2m clean build
- **Data Processing**: Real-time feature extraction at 100+ Hz

## Security Notes

- **No Remote Access**: Application is purely local
- **No Data Transmission**: All data stays on user's machine
- **Arduino CLI**: Subprocess model ensures isolation
- **Serial I/O**: Validated input with bounds checking
- **Model Deserialization**: JSON validation before parsing
- **File Operations**: Sandboxed to user project directories

⚠️ **Important**: Never commit sensitive data (API keys, credentials) to repositories.

## Roadmap

### v0.3.0 (Q2 2025)
- [ ] TensorFlow Lite model import/export
- [ ] ONNX model support
- [ ] Advanced anomaly detection (clustering, isolation forest)
- [ ] Real-time 3D gyroscope visualization
- [ ] Board profile management

### v0.4.0 (Q3 2025)
- [ ] Support for additional Arduino boards (MKR, Uno Rev3)
- [ ] Wireless upload via Bluetooth/WiFi
- [ ] Plugin system for custom integrations
- [ ] Cloud model management integration

### v0.5.0 (Q4 2025)
- [ ] Mobile app for monitoring
- [ ] Advanced debugging with breakpoints
- [ ] Collaborative development features
- [ ] Hardware abstraction layer (HAL)

### Backlog
- Multi-sketch project workspace
- Integrated documentation
- Community snippet gallery
- Commercial enterprise support

## FAQ

**Q: Why Rust?**
A: Rust provides memory safety, excellent performance, and cross-platform support without overhead.

**Q: Can I use other Arduino boards?**
A: Currently optimized for Nano 33 BLE Sense Rev2. Support for other boards coming in v0.3.

**Q: Do I need Arduino IDE installed?**
A: No, only Arduino CLI. NanoForge handles all IDE functionality.

**Q: Can I deploy models to other boards?**
A: Currently Nano 33 BLE. Extended board support planned for v0.4.

**Q: Is there a GUI installer?**
A: Yes, available in [Releases](https://github.com/nanoforge/nanoforge/releases) for Windows and macOS.

## Contributing

We welcome contributions! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

### Areas for Contribution
- Bug fixes and performance improvements
- Documentation and tutorials
- Example sketches and use cases
- Additional board support
- UI/UX improvements
- Testing and quality assurance

### Development Community

- **Issues**: Report bugs and request features [here](https://github.com/nanoforge/nanoforge/issues)
- **Discussions**: Share ideas and get help [here](https://github.com/nanoforge/nanoforge/discussions)
- **Code of Conduct**: See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)

## License

This project is licensed under the **MIT License** - see [LICENSE](LICENSE) file for details.

## Citation

If you use NanoForge in your research, please cite:

```bibtex
@software{nanoforge2025,
  title={NanoForge: Edge AI Development Environment for Arduino Nano 33 BLE Sense Rev2},
  author={NanoForge Contributors},
  year={2025},
  url={https://github.com/nanoforge/nanoforge}
}
```

## Contact & Support

- **GitHub Issues**: [Report a bug](https://github.com/nanoforge/nanoforge/issues/new?template=bug_report.md)
- **GitHub Discussions**: [Ask a question](https://github.com/nanoforge/nanoforge/discussions/new)
- **Email**: contact@nanoforge.dev (to be established)

## Acknowledgments

- Arduino community for hardware and CLI tools
- egui team for the excellent GUI framework
- Rust community for amazing libraries
- Contributors and early testers

---

**Made with ❤️ for embedded developers and IoT enthusiasts**

[![Star on GitHub](https://img.shields.io/github/stars/nanoforge/nanoforge?style=social)](https://github.com/nanoforge/nanoforge)
[![Follow on Twitter](https://img.shields.io/twitter/follow/nanoforge_dev?style=social)](https://twitter.com/nanoforge_dev)
