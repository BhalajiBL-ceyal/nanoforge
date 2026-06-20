# API Reference

## Public Module APIs

### ai Module

Feature extraction, anomaly detection, and model management.

#### SensorSample

```rust
pub struct SensorSample {
    pub timestamp_s: f64,
    pub values: [f64; 4],  // [ax, ay, az, mag]
}

impl SensorSample {
    pub fn csv_header() -> &'static str
    pub fn to_csv_line(&self) -> String
}
```

#### FeatureSnapshot

```rust
pub struct FeatureSnapshot {
    pub timestamp_s: f64,
    pub values: Vec<f64>,  // 24 statistical features
}
```

#### BaselineModel

Statistical anomaly detection model.

```rust
pub struct BaselineModel {
    pub name: String,
    pub feature_mean: Vec<f64>,
    pub feature_std: Vec<f64>,
    pub mean_distance: f64,
    pub std_distance: f64,
    pub sensitivity: f64,
    pub samples: usize,
}

impl BaselineModel {
    /// Compute anomaly score (0-100%)
    pub fn score(&self, features: &[f64]) -> f64
    
    /// Compute raw distance metric
    pub fn raw_distance(&self, features: &[f64]) -> f64
    
    /// Get status string ("Anomaly" or "Normal")
    pub fn status(&self, score: f64) -> &'static str
    
    /// Save model to JSON file
    pub fn save(&self, path: &Path) -> Result<(), String>
    
    /// Load model from JSON file
    pub fn load(path: &Path) -> Result<Self, String>
}
```

#### FeatureEngine

Real-time feature computation.

```rust
pub struct FeatureEngine {
    // Private internals
}

impl FeatureEngine {
    pub fn new() -> Self
    
    /// Push sensor sample, returns features when window complete
    pub fn push(&mut self, values: &[f64]) -> Option<FeatureSnapshot>
}
```

#### Functions

```rust
/// Train baseline model from feature history
pub fn train_baseline(
    features: &[FeatureSnapshot],
    name: &str
) -> Option<BaselineModel>

/// Parse anomaly score from serial line
pub fn parse_score_line(line: &str) -> Option<(f64, String)>

/// Generate deployment C++ sketch with model
pub fn deployment_sketch(
    model: Option<&BaselineModel>,
    imported: Option<&ImportedModel>
) -> String
```

**Constants:**
- `WINDOW_SIZE`: 128 samples
- `FEATURE_NAMES`: 24 feature names
- `FEATURE_NAMES.len()`: 24

---

### serial Module

Serial port management and communication.

#### PortInfo

```rust
pub struct PortInfo {
    pub name: String,           // e.g., "COM3"
    pub port_type: String,      // "USB", "PCI", "Bluetooth"
    pub vid: Option<u16>,       // Vendor ID
    pub pid: Option<u16>,       // Product ID
    pub board: Option<String>,  // e.g., "Arduino Nano 33 BLE"
    pub manufacturer: Option<String>,
}
```

#### SerialEvent

```rust
pub enum SerialEvent {
    Data(String),   // Received data
    Log(String),    // Diagnostic message
}
```

#### SerialMonitor

```rust
pub struct SerialMonitor {
    // Private, opaque handle
}

impl SerialMonitor {
    /// Open serial port and start background threads
    pub fn open(port_name: &str, baud_rate: u32) -> Result<Self, String>
    
    /// Send data to serial port
    pub fn send(&self, data: &str)
    
    /// Close connection gracefully
    pub fn close(&self)
    
    /// Check if still connected
    pub fn is_connected(&self) -> bool
    
    /// Retrieve accumulated events
    pub fn try_read(&self) -> Vec<SerialEvent>
}
```

#### Functions

```rust
/// Scan for available serial ports
pub fn scan_ports() -> Vec<PortInfo>

/// Trigger bootloader via 1200 baud touch
pub fn trigger_bootloader(port_name: &str) -> Result<(), String>

/// Wait for new port to appear after reset
pub fn wait_for_bootloader(
    original_ports: &[String],
    timeout: Duration
) -> Option<String>
```

**Arduino VID:**
- `0x2341` (standard Arduino VID)

---

### arduino_cli Module

Build system integration via Arduino CLI subprocess.

#### ConsoleMessage

```rust
pub enum ConsoleMessage {
    Stdout(String),
    Stderr(String),
    Status(String),
    Done { success: bool },
}
```

#### CliStatus

```rust
pub struct CliStatus {
    pub available: bool,
    pub version: String,
    pub error: Option<String>,
}
```

#### Functions

```rust
/// Check if Arduino CLI is available in PATH
pub fn check_cli() -> CliStatus

/// Extract core identifier from FQBN
/// Example: "arduino:mbed_nano:nano33ble" → "arduino:mbed_nano"
pub fn core_from_fqbn(fqbn: &str) -> String

/// Compile sketch (runs in background thread)
pub fn compile(
    fqbn: &str,
    project_dir: &Path,
    tx: mpsc::Sender<ConsoleMessage>
)

/// Upload firmware to board (runs in background thread)
pub fn upload(
    port: &str,
    fqbn: &str,
    project_dir: &Path,
    tx: mpsc::Sender<ConsoleMessage>
)

/// Install board core (runs in background thread)
pub fn install_core(
    core: &str,
    tx: mpsc::Sender<ConsoleMessage>
)

/// Install library (runs in background thread)
pub fn install_library(
    library_name: &str,
    tx: mpsc::Sender<ConsoleMessage>
)
```

---

### editor Module

Arduino/C++ syntax highlighting.

#### Functions

```rust
/// Generate syntax-highlighted LayoutJob for Arduino code
pub fn highlight(
    text: &str,
    font_id: egui::FontId,
    wrap_width: f32
) -> LayoutJob
```

**Color Palette** (One Dark theme):
- Keywords: Purple
- Types: Cyan
- Functions: Blue
- Strings: Green
- Comments: Gray
- Numbers: Orange
- Preprocessor: Red

---

### project Module

Arduino project file management.

#### Project

```rust
pub struct Project {
    pub name: String,
    pub dir: PathBuf,
    pub ino_path: PathBuf,
}

impl Project {
    /// Create new project in Documents folder
    pub fn create_new(name: &str) -> Result<Self, String>
    
    /// Open project from .ino file
    /// Auto-fixes directory/file name mismatches
    pub fn from_ino_path(path: &Path) -> Result<(Self, Option<String>), String>
    
    /// Get path for compilation
    pub fn compile_path(&self) -> &Path
    
    /// Ensure proper directory structure
    pub fn ensure_structure(&mut self) -> Result<Option<String>, String>
}
```

#### Functions

```rust
/// Get default sketch template
pub fn default_sketch() -> String

/// Read sketch from file
pub fn open_sketch(path: &Path) -> Result<String, String>

/// Write sketch to file
pub fn save_sketch(path: &Path, content: &str) -> Result<(), String>

/// Open project folder in file explorer
pub fn open_in_explorer(path: &Path)

/// Get Documents directory path
pub fn documents_dir() -> PathBuf
```

---

### sensor Module

Sensor data parsing and visualization.

#### SerialMode

```rust
pub enum SerialMode {
    Raw,    // Show raw serial output
    Sensor, // Parse and display values
}
```

#### Functions

```rust
/// Parse comma-separated sensor values
/// Returns Some(vec![v0, v1, v2, v3]) on success
pub fn parse_line(line: &str) -> Option<Vec<f64>>
```

**Channel Names:**
```rust
pub const CHANNEL_NAMES: &[&str] = &["ax", "ay", "az", "mag"];
```

**Channel Colors** (RGB tuples):
```rust
pub const CHANNEL_COLORS: &[(u8, u8, u8)] = &[
    (255, 99, 71),    // ax: tomato red
    (50, 205, 50),    // ay: lime green
    (65, 105, 225),   // az: royal blue
    (255, 165, 0),    // mag: orange
    // ... more colors
];
```

---

### plotter Module

Real-time data visualization.

#### Channel

```rust
pub struct Channel {
    pub name: String,
    pub values: VecDeque<f64>,
    pub visible: bool,
    pub color: egui::Color32,
}

impl Channel {
    pub fn new(name: &str, color: egui::Color32) -> Self
    pub fn push(&mut self, value: f64)
    pub fn clear(&mut self)
}
```

#### PlotBuffer

```rust
pub struct PlotBuffer {
    pub channels: Vec<Channel>,
}

impl PlotBuffer {
    /// Create buffer from channel specs
    pub fn new(names: &[&str], colors: &[(u8, u8, u8)]) -> Self
    
    /// Add multi-channel reading
    pub fn push_reading(&mut self, values: &[f64])
    
    /// Clear all channels
    pub fn clear(&mut self)
    
    /// Render plot in UI
    pub fn render(&self, ui: &mut egui::Ui)
    
    pub fn render_with_id(&self, ui: &mut egui::Ui, id: &str)
}
```

**Constants:**
- `MAX_SAMPLES`: 1000 (per channel)

---

### logger Module

CSV data logging.

#### DataLogger

```rust
pub struct DataLogger {
    // Private internals
}

impl DataLogger {
    pub fn new() -> Self
    
    /// Check if currently recording
    pub fn is_recording(&self) -> bool
    
    /// Get number of samples logged
    pub fn sample_count(&self) -> usize
    
    /// Get current file path
    pub fn file_path(&self) -> Option<&PathBuf>
    
    /// Start recording to file
    pub fn start(
        &mut self,
        path: PathBuf,
        channel_names: &[&str]
    ) -> Result<(), String>
    
    /// Log a sensor reading with timestamp
    pub fn log_reading(&mut self, values: &[f64]) -> Result<(), String>
    
    /// Stop recording and flush
    pub fn stop(&mut self) -> Option<PathBuf>
}
```

**CSV Format:**
```
timestamp_s,ax,ay,az,mag
0.000123,1.234,-0.567,9.876,10.234
0.000456,1.235,-0.568,9.877,10.235
...
```

---

## Type Definitions

### Common Types

```rust
// From Rust std library
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, Receiver};
use std::time::{Duration, Instant};

// egui types
use eframe::egui;
use egui::Color32;
use egui::text::LayoutJob;
```

### Supported Boards

| Board | FQBN | VID | PID |
|-------|------|-----|-----|
| Nano 33 BLE | `arduino:mbed_nano:nano33ble` | 0x2341 | 0x805A |
| Nano 33 IoT | `arduino:samd:nano_33_iot` | 0x2341 | 0x8054 |
| Arduino Uno | `arduino:avr:uno` | 0x2341 | 0x0043 |
| Arduino Mega | `arduino:avr:mega` | 0x2341 | 0x0042 |

---

## Error Handling

Most functions return `Result<T, String>` where:
- `Ok(value)`: Success with value
- `Err(message)`: Error with human-readable message

**Example:**
```rust
match SerialMonitor::open("COM3", 115200) {
    Ok(monitor) => println!("Connected!"),
    Err(e) => eprintln!("Failed: {}", e),
}
```

---

## Threading Model

Functions marked as running in background threads:
- `arduino_cli::compile()`
- `arduino_cli::upload()`
- `arduino_cli::install_core()`
- `arduino_cli::install_library()`
- `SerialMonitor::open()` - spawns reader/writer threads

These functions return immediately and communicate via message channels.

---

## Constants Reference

### AI/ML
- `ai::WINDOW_SIZE`: 128 samples per feature window
- `ai::FEATURE_NAMES`: ["ax_mean", "ay_mean", ..., "mag_var"] (24 total)

### Plotter
- `plotter::MAX_SAMPLES`: 1000 samples per channel

### Serial
- `serial::ARDUINO_VID`: 0x2341 (Arduino VID)

### Baud Rates (supported)
```rust
const BAUD_RATES: &[u32] = &[
    9600, 19200, 38400, 57600, 115200, 230400, 460800, 921600
];
```

For more examples, see [README.md](../README.md#usage-guide).
