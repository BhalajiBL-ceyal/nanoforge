# Architecture Guide

## System Overview

NanoForge is a desktop application built with Rust and egui that provides an integrated development environment for Arduino Nano 33 BLE Sense Rev2 microcontrollers. The architecture emphasizes modularity, real-time performance, and clear separation of concerns.

## Module Architecture

### Core Modules

```
main.rs
  ├── Initializes eframe window
  └── Delegates to ui.rs

ui.rs (State Machine)
  ├── Application state container
  ├── Event handling
  ├── Polling loops (console, serial, auto-save)
  └── Delegates to sub-modules

editor.rs (Syntax Highlighting)
  ├── Tokenizer for C++/Arduino
  ├── LayoutJob generation
  └── Color palette (One Dark theme)

serial.rs (Hardware I/O)
  ├── Port detection (VID/PID matching)
  ├── SerialMonitor (multi-threaded)
  │   ├── Reader thread
  │   └── Writer thread
  └── Bootloader triggering

arduino_cli.rs (Build System)
  ├── CLI subprocess wrapper
  ├── Compile, Upload, Install
  └── Stream output capture

ai.rs (Machine Learning)
  ├── Feature extraction (24 features)
  ├── BaselineModel (statistical)
  ├── Anomaly scoring
  └── Code generation

project.rs (Project Management)
  ├── Project structure validation
  ├── File I/O operations
  └── Sketch templates

sensor.rs (Data Parsing)
  ├── CSV line parsing
  └── Channel definitions

plotter.rs (Visualization)
  ├── PlotBuffer (rolling buffers)
  ├── Channel management
  └── egui_plot rendering

logger.rs (Data Recording)
  ├── CSV file writing
  ├── Timestamped samples
  └── Sample counting
```

## Data Flow

### 1. Serial Input Pipeline

```
Hardware (Arduino)
    ↓
Serial Port
    ↓
Reader Thread (serial.rs)
    ↓
SerialEvent Channel
    ↓
ui.rs - poll_serial()
    ↓
sensor::parse_line()
    ↓
[parse success]
    ├→ plotter.push_reading()
    ├→ logger.log_reading()
    ├→ dataset.push()
    └→ feature_engine.push() → AI scoring
```

### 2. Compilation Pipeline

```
User clicks "Compile"
    ↓
ui.rs - do_compile()
    ↓
project.ensure_structure()
    ↓
project.save_sketch()
    ↓
arduino_cli::compile()
    ├→ Thread spawn
    ├→ arduino-cli subprocess
    ├→ Stream stdout/stderr
    └→ ConsoleMessage channel
    ↓
ui.rs - poll_console()
    ├→ Append to console_output
    └→ Update status
```

### 3. AI Detection Pipeline

```
Sensor Data
    ↓
feature_engine.push(values)
    ├→ Buffer samples (128 window)
    ├→ Compute 24 features
    └→ FeatureSnapshot
    ↓
[if detection_enabled]
    ├→ baseline_model.score(features)
    ├→ Compute z-score
    └→ Anomaly score (0-100%)
    ↓
score_plot_buffer.push()
```

## State Management

### NanoForgeApp Structure

The main application state is contained in the `NanoForgeApp` struct with these major sections:

**Hardware State**
- `cli_available`: Arduino CLI detection
- `ports`: Available serial ports
- `selected_port`: User selection
- `selected_board`: FQBN selection
- `selected_baud`: Baud rate

**Project State**
- `project`: Current project path
- `code`: Editor text content
- `unsaved`: Dirty flag
- `last_edit`: Auto-save timer

**Serial State**
- `serial_monitor`: Active connection
- `serial_output`: Display buffer
- `serial_input`: Input field
- `auto_reconnect`: Persistence flag

**Data State**
- `dataset`: Accumulated samples
- `feature_history`: Extracted features
- `baseline_model`: Loaded anomaly model
- `plot_buffer`: Real-time visualization

**Operation State**
- `is_compiling`: Compile in-progress
- `is_uploading`: Upload in-progress
- `console_rx`: Build output channel
- `serial_conn_rx`: Connection channel

## Threading Model

### Thread Responsibilities

1. **Main UI Thread** (egui)
   - Event handling
   - Frame rendering
   - State updates

2. **Serial Reader Thread**
   - Reads from serial port
   - Sends SerialEvent messages
   - Handles connection errors

3. **Serial Writer Thread**
   - Writes user input to serial
   - Handles command queue

4. **Compilation Thread** (spawned)
   - Runs arduino-cli
   - Streams output
   - Captures exit code

5. **Upload Thread** (spawned)
   - Triggers bootloader
   - Uploads firmware
   - Streams build output

### Message Passing

- **SerialEvent Channel**: Reader → UI (data/logs)
- **SerialCmd Channel**: UI → Writer (send/close)
- **ConsoleMessage Channel**: CLI → UI (build output)
- **SerialMonitor Connection**: Async connection result

## Performance Characteristics

### Memory Usage

- **Base Application**: ~30-40 MB
- **Plot Buffers** (1000 samples each): ~50 MB
- **Total Typical**: 80-100 MB

### CPU Usage

- **Idle**: <1% per core
- **Serial Reading**: <1% per core
- **Plotting**: 5-10% (depending on sample rate)
- **UI Rendering**: 10-15% (60 FPS)

### Latency

- **Serial Read**: <1ms
- **Feature Extraction**: <10ms (per 128-sample window)
- **Anomaly Scoring**: <1ms
- **Plot Update**: <50ms (entire UI)

## Concurrency Model

NanoForge uses a hybrid threading model:

1. **Event-Driven UI**: Single main thread with egui
2. **Background Workers**: Separate threads for I/O
3. **Message Channels**: Communication via mpsc
4. **No Locks**: Lock-free channel design

This avoids deadlocks while maintaining responsiveness.

## Error Handling Strategy

### Serial Errors
- Timeout: Suppressed in logs
- Disconnection: Triggers auto-reconnect if enabled
- Parse errors: Silently ignored

### Build Errors
- CLI not found: Status bar warning
- Compilation failure: Console output + helpful hints
- Upload failure: Specific error messages

### File Errors
- Permission denied: User dialog
- Not found: Graceful fallback
- I/O errors: Logged with recovery attempts

## Extension Points

### Adding New Boards

1. Update `serial.rs::identify_board()` with VID/PID
2. Add FQBN to `ui.rs::BOARDS`
3. Test bootloader detection

### Adding New Features

1. Create data structure
2. Add to `NanoForgeApp` struct
3. Update polling/update logic
4. Integrate into UI rendering

### Adding New Plots

1. Create `PlotBuffer` in app init
2. Push data in poll loop
3. Add rendering to UI
4. Update tab system

## Testing Strategy

### Unit Tests
- `ai.rs`: Feature computation, model scoring
- `sensor.rs`: CSV parsing
- `editor.rs`: Syntax highlighting
- `project.rs`: Path handling

### Integration Tests
- Serial communication
- Compilation workflow
- Model training/deployment

### Manual Testing
- Cross-platform builds
- Hardware interaction
- UI responsiveness

## Known Limitations

1. **Single Board**: Optimized for Nano 33 BLE Sense Rev2
2. **Serial Speed**: Limited by hardware (921600 baud max)
3. **Buffer Size**: 1000-sample rolling window
4. **Model Size**: JSON-based baseline models only
5. **Deployment**: Code generation for baseline models only

## Future Architecture Improvements

1. **Plugin System**: Allow third-party extensions
2. **Configuration**: TOML-based project settings
3. **GPU Acceleration**: WGPU for visualization
4. **Remote Development**: WebSocket support
5. **Database Backend**: SQLite for long-term data
