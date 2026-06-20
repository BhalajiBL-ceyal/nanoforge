# Development Setup Guide

## Environment Setup

### 1. Rust Installation

```bash
# Install via rustup (recommended)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add to PATH (or restart terminal)
source $HOME/.cargo/env

# Verify installation
rustc --version
cargo --version
```

### 2. Clone Repository

```bash
git clone https://github.com/nanoforge/nanoforge.git
cd nanoforge
```

### 3. Install Dependencies

#### Linux
```bash
# Ubuntu/Debian
sudo apt-get update
sudo apt-get install -y \
    build-essential \
    pkg-config \
    libudev-dev \
    libssl-dev

# Fedora
sudo dnf install -y \
    gcc \
    pkg-config \
    udev-devel \
    openssl-devel
```

#### macOS
```bash
# Via Homebrew
brew install pkg-config

# XCode command line tools (if needed)
xcode-select --install
```

#### Windows
- No additional dependencies required
- Visual Studio Build Tools (optional but recommended)

### 4. Arduino CLI Setup

```bash
# Windows
winget install ArduinoSA.ArduinoCLI

# macOS
brew install arduino-cli

# Linux
curl -fsSL https://raw.githubusercontent.com/arduino/arduino-cli/master/install.sh | sh

# Initialize and install Nano 33 BLE core
arduino-cli config init
arduino-cli core update-index
arduino-cli core install arduino:mbed_nano
```

### 5. IDE Setup (Recommended: VS Code)

#### VS Code Extensions
- **rust-analyzer**: Language support
- **Rust Test Explorer**: Test runner
- **CodeLLDB**: Debugger (optional)

```bash
# Install extensions from VS Code marketplace
# Or from command line:
code --install-extension rust-lang.rust-analyzer
code --install-extension Swellaby.vscode-rust-test-explorer
```

#### VS Code Settings

Create `.vscode/settings.json`:

```json
{
  "[rust]": {
    "editor.formatOnSave": true,
    "editor.defaultFormatter": "rust-lang.rust-analyzer"
  },
  "rust-analyzer.checkOnSave.command": "clippy",
  "rust-analyzer.inlayHints.enable": true
}
```

## Building the Project

### Development Build

```bash
# Debug build (faster compilation)
cargo build

# Run directly
cargo run

# Run with logging
RUST_LOG=debug cargo run
```

### Release Build

```bash
# Optimized build
cargo build --release

# Run release binary
./target/release/nanoforge

# On Windows
.\target\release\nanoforge.exe
```

### Specific Target Build

```bash
# Add target
rustup target add x86_64-unknown-linux-gnu
# or aarch64-apple-darwin for M1 Macs

# Build for specific target
cargo build --target x86_64-unknown-linux-gnu --release
```

## Code Quality Tools

### Formatting

```bash
# Check formatting
cargo fmt -- --check

# Apply formatting
cargo fmt
```

### Linting

```bash
# Run clippy (strict mode)
cargo clippy -- -D warnings

# Run clippy with suggestions
cargo clippy
```

### Testing

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_feature_extraction

# Run with output
cargo test -- --nocapture

# Run tests in release mode
cargo test --release
```

### Documentation

```bash
# Generate and open documentation
cargo doc --no-deps --open

# Check documentation
cargo test --doc
```

## Debugging

### Using RUST_LOG

```bash
# Debug level
RUST_LOG=debug cargo run

# Trace level
RUST_LOG=trace cargo run

# Specific module
RUST_LOG=nanoforge::serial=debug cargo run
```

### Using VS Code Debugger

1. Install **CodeLLDB** extension
2. Create `.vscode/launch.json`:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "lldb",
      "request": "launch",
      "name": "Debug",
      "cargo": {
        "args": [
          "build",
          "--bin=nanoforge",
          "--package=nanoforge"
        ],
        "filter": {
          "name": "nanoforge",
          "kind": "bin"
        }
      },
      "args": [],
      "cwd": "${workspaceFolder}"
    }
  ]
}
```

3. Press F5 or go to Run → Start Debugging

## Git Workflow

### Feature Development

```bash
# Create feature branch
git checkout -b feature/my-feature

# Make changes, commit
git add .
git commit -m "Add: my feature"

# Push and create PR
git push origin feature/my-feature
```

### Before Committing

```bash
# Format code
cargo fmt

# Run linter
cargo clippy

# Run tests
cargo test

# Update CHANGELOG.md
# Edit docs if needed
```

### Commit Message Convention

```
Type: Description

Body with details if needed

Fixes: #123
```

Types: `Add`, `Fix`, `Update`, `Refactor`, `Docs`, `Test`, `Chore`

## Dependencies Management

### Adding a Dependency

```bash
# Add a crate
cargo add serde --features derive

# Add dev dependency
cargo add --dev tokio
```

### Checking for Outdated Dependencies

```bash
# Install cargo-outdated
cargo install cargo-outdated

# Check versions
cargo outdated

# Update dependencies
cargo update
```

### Security Audit

```bash
# Install cargo-audit
cargo install cargo-audit

# Run audit
cargo audit
```

## Continuous Integration

Tests automatically run on:
- Every push to `main` and `develop` branches
- Every pull request

CI checks:
- `cargo test` (all platforms)
- `cargo fmt --check`
- `cargo clippy -- -D warnings`
- Multi-platform builds (Linux, Windows, macOS)

## Troubleshooting

### Issue: "arduino-cli not found"

**Solution:**
```bash
# Ensure Arduino CLI is in PATH
which arduino-cli  # or 'where' on Windows

# Or set explicit path
export ARDUINO_CLI_PATH=/path/to/arduino-cli
```

### Issue: "libudev-dev not found" (Linux)

**Solution:**
```bash
sudo apt-get install libudev-dev
# or for Fedora:
sudo dnf install udev-devel
```

### Issue: Slow Compilation

**Solution:**
```bash
# Use faster linker (Linux/macOS)
cargo install mold
export RUSTFLAGS="-C link-arg=-fuse-ld=mold"
cargo build

# Or use sccache for incremental builds
cargo install sccache
export RUSTC_WRAPPER=sccache
```

### Issue: Serial Port Permission Denied (Linux)

**Solution:**
```bash
# Add user to dialout group
sudo usermod -a -G dialout $USER
# Log out and back in for changes to take effect
```

## Performance Profiling

### Compile Time

```bash
# Measure compile time
time cargo build --release

# Verbose output
cargo build -v --timings
```

### Runtime Profiling

```bash
# Using Linux perf
perf record -g ./target/release/nanoforge
perf report
```

## Documentation

### Writing Docs

1. Add doc comments to public items:

```rust
/// Compiles the Arduino sketch.
///
/// # Arguments
/// * `fqbn` - Fully Qualified Board Name
/// * `project_dir` - Path to project directory
///
/// # Errors
/// Returns error if compilation fails
pub fn compile(fqbn: &str, project_dir: &Path) { }
```

2. Generate and view:

```bash
cargo doc --no-deps --open
```

3. Test doc examples:

```bash
cargo test --doc
```

## Useful Commands Reference

| Command | Purpose |
|---------|---------|
| `cargo check` | Fast syntax check |
| `cargo build` | Debug build |
| `cargo build --release` | Optimized build |
| `cargo run` | Build and run |
| `cargo test` | Run all tests |
| `cargo fmt` | Format code |
| `cargo clippy` | Lint check |
| `cargo clean` | Remove build artifacts |
| `cargo doc` | Generate docs |

## Project Structure Reference

```
src/
├── main.rs          # Entry point
├── ui.rs            # Main application
├── editor.rs        # Syntax highlighting
├── serial.rs        # Serial communication
├── arduino_cli.rs   # Build integration
├── ai.rs            # ML/AI features
├── sensor.rs        # Data parsing
├── project.rs       # Project management
├── plotter.rs       # Visualization
└── logger.rs        # Data logging

tests/
└── integration/     # Integration tests

examples/
└── blink/          # Example sketch
```

For more information, see [CONTRIBUTING.md](../CONTRIBUTING.md).
