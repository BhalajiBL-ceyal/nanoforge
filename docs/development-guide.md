# Development Guide

## Project Overview

NanoForge is a Rust desktop application for Arduino development with integrated Edge AI capabilities. This guide explains how to contribute to the codebase.

## Architecture Overview

The application follows a modular architecture with clear separation of concerns:

- **UI Layer** (`ui.rs`): State machine handling user interactions
- **Hardware Layer** (`serial.rs`, `arduino_cli.rs`): Device communication
- **Data Processing Layer** (`sensor.rs`, `ai.rs`): Analysis and ML
- **Visualization Layer** (`plotter.rs`, `editor.rs`): User-facing display
- **Persistence Layer** (`logger.rs`, `project.rs`): File I/O

## Code Organization

### Module Responsibilities

```
main.rs              - Application entry point, window setup
├── ui.rs           - Main state machine (largest module)
├── serial.rs       - Serial port enumeration and I/O
├── arduino_cli.rs  - Build system integration
├── editor.rs       - Syntax highlighting engine
├── ai.rs           - Feature extraction and ML models
├── sensor.rs       - Data parsing (simple utilities)
├── project.rs      - Project structure management
├── plotter.rs      - Plotting and visualization
└── logger.rs       - CSV data logging
```

### Module Patterns

Each module follows these conventions:

1. **Data structures first**: Define types at the top
2. **Public API**: Clear, well-documented public functions
3. **Implementation details**: Private helper functions
4. **Error handling**: Return `Result<T, String>` for fallible operations
5. **Comments**: Explain non-obvious logic

**Example:**
```rust
// ── Type definitions ──────────────────────────────
pub struct MyType { ... }

// ── Public API ────────────────────────────────────
pub fn public_function(args: Type) -> Result<Output, String> { ... }

// ── Implementation helpers ────────────────────────
fn helper_function(args: Type) -> Output { ... }
```

## Adding New Features

### 1. Serial Port Feature

To add a new serial-related feature:

**File**: `src/serial.rs`

```rust
// 1. Add to PortInfo struct if new data needed
pub struct PortInfo {
    // ... existing fields
    pub new_field: Option<String>,
}

// 2. Update scan_ports() function
pub fn scan_ports() -> Vec<PortInfo> {
    // ... extract new_field when creating PortInfo
}

// 3. Test the changes
#[cfg(test)]
mod tests {
    #[test]
    fn test_scan_ports_includes_new_field() {
        // ...
    }
}
```

### 2. Data Processing Feature

To add feature extraction or AI capability:

**File**: `src/ai.rs`

```rust
// 1. Add feature to FeatureSnapshot
pub struct FeatureSnapshot {
    pub timestamp_s: f64,
    pub values: Vec<f64>,  // Add new feature index here
}

// 2. Update FEATURE_NAMES
pub const FEATURE_NAMES: &[&str] = &[
    // ... existing names
    "new_feature_name",
];

// 3. Implement computation in FeatureEngine::compute()
fn compute(&self, timestamp_s: f64) -> FeatureSnapshot {
    let mut values = Vec::new();
    // ... compute features
    values.push(new_feature_calculation);
    
    FeatureSnapshot { timestamp_s, values }
}
```

### 3. UI Panel Feature

To add a new UI panel or widget:

**File**: `src/ui.rs`

```rust
// 1. Add state to NanoForgeApp struct
pub struct NanoForgeApp {
    // ... existing fields
    my_new_panel_state: MyPanelState,
}

// 2. Update ui() update method
fn update(&mut self, ctx: &egui::Context) {
    // ... render your panel
    my_panel_ui(ctx, &mut self.my_new_panel_state);
}

// 3. Implement helper function
fn my_panel_ui(ctx: &egui::Context, state: &mut MyPanelState) {
    egui::Window::new("My Panel").show(ctx, |ui| {
        // UI code here
    });
}
```

## Coding Standards

### Style Guidelines

1. **Naming**:
   - Functions: `snake_case`
   - Types/Structs: `PascalCase`
   - Constants: `SCREAMING_SNAKE_CASE`
   - Modules: `snake_case`

2. **Comments**:
   - Doc comments (`///`) for public items
   - Regular comments for complex logic
   - Section markers: `// ── Category ────────────`

3. **Line Length**: 100 characters (pragmatic limit)

4. **Formatting**:
   - Run `cargo fmt` before committing
   - Use `cargo clippy` to catch issues

### Error Handling

Use `Result<T, String>` for fallible operations:

```rust
// Good
pub fn risky_operation(input: &str) -> Result<Output, String> {
    if invalid(input) {
        return Err("Invalid input: ...".to_string());
    }
    Ok(process(input))
}

// Avoid
pub fn risky_operation(input: &str) -> Output {
    // unwrap() can panic
}
```

### Concurrency

When using threads or channels:

```rust
// Use mpsc channels for communication
let (tx, rx) = mpsc::channel::<Message>();

// Spawn thread
thread::spawn(move || {
    let result = expensive_operation();
    let _ = tx.send(result);  // Ignore send errors gracefully
});

// Receive in UI thread
if let Ok(result) = rx.try_recv() {
    // Process result
}
```

## Testing

### Unit Tests

Write tests in the same file:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_line_valid_input() {
        let result = parse_line("1.0,2.0,3.0,4.0");
        assert_eq!(result, Some(vec![1.0, 2.0, 3.0, 4.0]));
    }

    #[test]
    fn test_parse_line_invalid_input() {
        let result = parse_line("not,valid,data");
        assert_eq!(result, None);
    }
}
```

### Running Tests

```bash
# All tests
cargo test

# Specific test
cargo test test_parse_line

# With output
cargo test -- --nocapture

# Debug mode (faster iteration)
cargo test
```

## Debugging

### Debug Output

```rust
// Print debug info
eprintln!("Debug: {:?}", variable);

// Use debug assertions
debug_assert!(condition, "Message");

// Enable logging
RUST_LOG=debug cargo run
```

### Using VS Code Debugger

See [setup.md](setup.md#using-vs-code-debugger) for configuration.

## Performance Optimization

### Profiling

Identify bottlenecks:

```bash
# Compile with debug symbols
cargo build --release

# Profile on Linux
perf record ./target/release/nanoforge
perf report
```

### Common Optimizations

1. **Reduce Allocations**:
   ```rust
   // Avoid repeated allocations
   let mut buffer = Vec::with_capacity(1000);
   for item in items {
       buffer.push(item);
   }
   ```

2. **Use References**:
   ```rust
   // Avoid cloning
   fn process(data: &[f64]) -> f64 {  // Not &Vec<f64>
       // ...
   }
   ```

3. **Cache Results**:
   ```rust
   // Don't recompute repeatedly
   let cached_result = expensive_computation();
   // reuse cached_result
   ```

## Documentation

### Doc Comments

Use `///` for public items:

```rust
/// Compiles the Arduino sketch for the given board.
///
/// # Arguments
/// * `fqbn` - Fully Qualified Board Name (e.g., "arduino:mbed_nano:nano33ble")
/// * `project_dir` - Path to directory containing .ino file
///
/// # Errors
/// Returns an error if Arduino CLI not found or compilation fails
///
/// # Example
/// ```ignore
/// compile("arduino:mbed_nano:nano33ble", Path::new("my_project"))?;
/// ```
pub fn compile(fqbn: &str, project_dir: &Path) -> Result<(), String> {
    // ...
}
```

### Update README

If adding user-visible features, update README.md:

1. Add to Features section
2. Add usage example
3. Update Architecture diagram if needed

## Common Tasks

### Adding a New Board

1. **Update** `serial.rs::identify_board()` with VID/PID
2. **Add FQBN** to `ui.rs::BOARDS`
3. **Test** port detection and bootloader
4. **Document** in README

### Adding a Library Integration

1. **Create module** `src/library_name.rs`
2. **Implement wrapper** for library functions
3. **Add to** `main.rs` mod declarations
4. **Document** public API

### Adding a Plot

1. **Create PlotBuffer** in `NanoForgeApp::new()`
2. **Push data** in appropriate polling function
3. **Render** in `update()` method
4. **Add tab** if needed in `CenterTab` enum

## Version Management

### Semantic Versioning

NanoForge follows [Semantic Versioning](https://semver.org/):

- **MAJOR**: Breaking changes
- **MINOR**: New features (backward compatible)
- **PATCH**: Bug fixes

### Release Process

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Commit: `chore: bump version to X.Y.Z`
4. Tag: `git tag -a vX.Y.Z -m "Release X.Y.Z"`
5. Push: `git push origin main --tags`

## Dependencies

### Adding a Dependency

```bash
# Add to Cargo.toml
cargo add dependency_name

# With features
cargo add dependency_name --features "feature1,feature2"
```

### Dependency Guidelines

- Minimize external dependencies
- Prefer stable, well-maintained crates
- Check for security issues: `cargo audit`
- Document why each dependency is needed

## Git Workflow

### Branch Naming

- Feature: `feature/description`
- Bug fix: `fix/description`
- Documentation: `docs/description`
- Refactor: `refactor/description`

### Commit Message Format

```
Type: Brief description

Optional longer explanation with more context.
Can be multiple lines.

Fixes #123
Related to #456
```

Types: `Add`, `Fix`, `Update`, `Refactor`, `Docs`, `Test`, `Chore`

## Getting Help

- Check [docs/](docs/) folder for detailed guides
- Read [README.md](README.md) for overview
- Review [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines
- Search existing [Issues](https://github.com/nanoforge/nanoforge/issues)
- Ask in [Discussions](https://github.com/nanoforge/nanoforge/discussions)

## Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [egui Documentation](https://docs.rs/egui/)
- [Arduino CLI Docs](https://arduino.github.io/arduino-cli/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
