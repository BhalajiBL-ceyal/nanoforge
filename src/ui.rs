// ui.rs — NanoForge application state and egui interface.
// Layout: Top (toolbar) → Left (editor) → Right (serial) → Center (console/plot/sensors)
// Bottom (status bar) — all panels have constrained widths.

use eframe::egui;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::arduino_cli::{self, ConsoleMessage};
use crate::ai::{self, BaselineModel, FeatureEngine, FeatureSnapshot, ImportedModel, SensorSample};
use crate::editor;
use crate::logger::DataLogger;
use crate::plotter::PlotBuffer;
use crate::project::{self, Project};
use crate::sensor::{self, SerialMode};
use crate::serial::{self, PortInfo, SerialMonitor};

// ── Constants ────────────────────────────────────────────────────────────────

const BOARDS: &[(&str, &str)] = &[
    ("Arduino Nano 33 BLE", "arduino:mbed_nano:nano33ble"),
    ("Arduino Uno", "arduino:avr:uno"),
    ("Arduino Mega 2560", "arduino:avr:mega"),
    ("Arduino Nano", "arduino:avr:nano"),
];

const BAUD_RATES: &[u32] = &[9600, 19200, 38400, 57600, 115200, 230400, 460800, 921600];
const SCORE_NAMES: &[&str] = &["score"];
const SCORE_COLORS: &[(u8, u8, u8)] = &[(255, 80, 80)];

const AUTO_SAVE_DELAY: Duration = Duration::from_secs(5);
const RECONNECT_DELAY: Duration = Duration::from_secs(2);

// ── Center panel tab ─────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum CenterTab {
    Code,
    Monitor,
    Plot,
    Data,
    Ai,
}

// ── Application State ────────────────────────────────────────────────────────

pub struct NanoForgeApp {
    // CLI
    cli_available: bool,
    #[allow(dead_code)]
    cli_version: String,

    // Board / port
    selected_board: usize,
    ports: Vec<PortInfo>,
    selected_port: Option<usize>,
    selected_baud: usize,

    // Project
    project: Option<Project>,
    code: String,
    unsaved: bool,
    last_edit: Option<Instant>,
    show_new_project_dialog: bool,
    new_project_name: String,

    // Console (build output)
    console_output: Vec<String>,
    console_rx: Option<mpsc::Receiver<ConsoleMessage>>,

    // Serial monitor
    serial_monitor: Option<SerialMonitor>,
    serial_output: String,
    serial_input: String,
    serial_line_buf: String,
    serial_mode: SerialMode,
    auto_reconnect: bool,
    last_reconnect: Option<Instant>,
    serial_history: Vec<String>,
    paused_serial: bool,
    serial_conn_rx: Option<mpsc::Receiver<Result<SerialMonitor, String>>>,

    // Plotter
    plot_buffer: PlotBuffer,
    feature_plot_buffer: PlotBuffer,
    score_plot_buffer: PlotBuffer,
    plot_frozen: bool,
    latest_values: Option<Vec<f64>>,

    // Logger
    logger: DataLogger,
    dataset: Vec<SensorSample>,
    dataset_recording_started: Option<Instant>,
    feature_engine: FeatureEngine,
    latest_features: Option<FeatureSnapshot>,
    feature_history: Vec<FeatureSnapshot>,
    training_features: Vec<FeatureSnapshot>,
    training_active: bool,
    detection_enabled: bool,
    baseline_model: Option<BaselineModel>,
    imported_model: Option<ImportedModel>,
    model_path: Option<PathBuf>,
    ai_score: Option<f64>,
    ai_status: String,

    // Operation flags
    is_compiling: bool,
    is_uploading: bool,
    auto_monitor: bool,
    auto_upload: bool,
    reconnect_after_upload: bool,
    post_upload_reconnect_time: Option<Instant>,
    debug_serial: bool,
    training_start: Option<Instant>,
    training_duration: Duration,
    ai_sensitivity: f64,

    // UI state
    center_tab: CenterTab,
    ui_scale: f32,
    status: String,
    suggested_libraries: Vec<String>,
}

// ── Construction ─────────────────────────────────────────────────────────────

impl NanoForgeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Dark theme
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(30, 30, 36);
        visuals.window_fill = egui::Color32::from_rgb(30, 30, 36);
        visuals.extreme_bg_color = egui::Color32::from_rgb(22, 22, 28);
        cc.egui_ctx.set_visuals(visuals);
        apply_font_size(&cc.egui_ctx, 16.0);

        let cli = arduino_cli::check_cli();
        let ports = serial::scan_ports();

        let auto_port = ports
            .iter()
            .position(|p| p.board.as_deref() == Some("Arduino Nano 33 BLE"));

        let status = if cli.available {
            format!("Ready — {}", cli.version)
        } else {
            "⚠ Arduino CLI not found".into()
        };

        let plot_buffer = PlotBuffer::new(
            sensor::CHANNEL_NAMES,
            sensor::CHANNEL_COLORS,
        );
        let feature_plot_buffer = PlotBuffer::new(
            ai::FEATURE_NAMES,
            sensor::CHANNEL_COLORS,
        );
        let score_plot_buffer = PlotBuffer::new(SCORE_NAMES, SCORE_COLORS);
        let model_path = default_model_path();
        let baseline_model = BaselineModel::load(&model_path).ok();

        let mut app = Self {
            cli_available: cli.available,
            cli_version: cli.version.clone(),
            selected_board: 0,
            ports,
            selected_port: auto_port,
            selected_baud: 4, // 115200
            project: None,
            code: project::default_sketch(),
            unsaved: false,
            last_edit: None,
            show_new_project_dialog: false,
            new_project_name: String::new(),
            console_output: Vec::new(),
            console_rx: None,
            serial_monitor: None,
            serial_output: String::new(),
            serial_input: String::new(),
            serial_line_buf: String::new(),
            serial_mode: SerialMode::Raw,
            auto_reconnect: false,
            last_reconnect: None,
            serial_history: Vec::new(),
            paused_serial: false,
            serial_conn_rx: None,
            plot_buffer,
            feature_plot_buffer,
            score_plot_buffer,
            plot_frozen: false,
            latest_values: None,
            logger: DataLogger::new(),
            dataset: Vec::new(),
            dataset_recording_started: None,
            feature_engine: FeatureEngine::new(),
            latest_features: None,
            feature_history: Vec::new(),
            training_features: Vec::new(),
            training_active: false,
            detection_enabled: baseline_model.is_some(),
            baseline_model,
            imported_model: None,
            model_path: Some(model_path),
            ai_score: None,
            ai_status: "Waiting".to_string(),
            is_compiling: false,
            is_uploading: false,
            auto_monitor: false,
            auto_upload: false,
            reconnect_after_upload: false,
            post_upload_reconnect_time: None,
            debug_serial: false,
            training_start: None,
            training_duration: Duration::from_secs(10),
            ai_sensitivity: 2.0,
            center_tab: CenterTab::Code,
            ui_scale: 1.0, // Default to Small
            status,
            suggested_libraries: Vec::new(),
        };

        // Startup logs
        if app.cli_available {
            app.log(&format!("✓ {}", cli.version));
        } else {
            app.log("⚠ Arduino CLI not found in PATH");
            app.log("  https://arduino.github.io/arduino-cli/installation/");
        }

        let port_lines: Vec<String> = app.ports.iter().map(|p| {
            let board = p.board.as_deref().unwrap_or("Unknown");
            format!("  {} — {} [{}]", p.name, board, p.port_type)
        }).collect();
        if port_lines.is_empty() {
            app.log("No serial ports detected.");
        } else {
            app.log(&format!("Found {} port(s):", port_lines.len()));
            for l in port_lines { app.log(&l); }
        }

        if auto_port.is_some() {
            app.log("✓ Nano 33 BLE auto-selected.");
        }

        app
    }

    fn log(&mut self, msg: &str) {
        self.console_output.push(msg.to_string());
    }

    fn font_size(&self) -> f32 {
        if self.ui_scale > 1.4 {
            18.0
        } else if self.ui_scale > 1.1 {
            16.0
        } else {
            14.0
        }
    }

    // ── Polling ──────────────────────────────────────────────────────────────

    fn poll_console(&mut self) {
        let messages: Vec<ConsoleMessage> = self
            .console_rx
            .as_ref()
            .map(|rx| rx.try_iter().collect())
            .unwrap_or_default();

        let mut done = false;
        let mut trigger_upload = false;
        for msg in messages {
            match msg {
                ConsoleMessage::Stdout(line) => self.console_output.push(line),
                ConsoleMessage::Stderr(line) => {
                    // Check for missing library errors
                    // Pattern: fatal error: WiFi.h: No such file or directory
                    if line.contains("No such file or directory") && line.contains(".h") {
                        if let Some(start) = line.find("fatal error: ") {
                            let part = &line[start + 13..];
                            if let Some(end) = part.find(".h") {
                                let lib = part[..end].trim().to_string();
                                if !self.suggested_libraries.contains(&lib) {
                                    self.suggested_libraries.push(lib);
                                }
                            }
                        }
                    }
                    self.console_output.push(format!("ERR: {}", line));
                }
                ConsoleMessage::Status(line) => {
                    self.status = line.clone();
                    self.console_output.push(line);
                }
                ConsoleMessage::Done { success } => {
                    if self.is_compiling {
                        self.is_compiling = false;
                        self.status = if success {
                            "✓ Compilation successful".into()
                        } else {
                            "✗ Compilation failed".into()
                        };
                        self.console_output.push(self.status.clone());

                        if success && self.auto_upload {
                            self.auto_upload = false;
                            trigger_upload = true;
                        } else if !success {
                            self.auto_upload = false;
                        }
                    }
                    if self.is_uploading {
                        self.is_uploading = false;
                        if success {
                            self.status = "✓ Upload successful".into();
                            self.console_output.push(self.status.clone());
                            if self.reconnect_after_upload || self.auto_monitor {
                                self.reconnect_after_upload = false;
                                self.post_upload_reconnect_time = Some(Instant::now() + Duration::from_millis(1500));
                            }
                        } else {
                            self.status = "✗ Upload failed".into();
                            self.console_output.push(self.status.clone());
                        }
                    }
                    done = true;
                }
            }
        }
        if done {
            self.console_rx = None;
        }

        if trigger_upload {
            self.do_upload();
        }
    }

    fn poll_serial_connection(&mut self) {
        let Some(rx) = &self.serial_conn_rx else { return; };
        
        if let Ok(result) = rx.try_recv() {
            match result {
                Ok(mon) => {
                    self.serial_monitor = Some(mon);
                    self.serial_output.clear();
                    self.serial_line_buf.clear();
                    self.status = "✓ Serial connected".into();
                    // Log connection details
                    let port = self.selected_port_name().unwrap_or("unknown");
                    let baud = BAUD_RATES[self.selected_baud];
                    self.log(&format!("🟢 Serial: {} @ {} baud", port, baud));
                }
                Err(e) => {
                    self.log(&format!("✗ Serial failed: {}", e));
                    self.status = "Serial connection failed".into();
                }
            }
            self.serial_conn_rx = None;
        }
    }

    fn poll_serial(&mut self) {
        // Detect disconnection
        if let Some(mon) = &self.serial_monitor {
            if !mon.is_connected() {
                let was_auto = self.auto_reconnect;
                self.stop_serial_monitor();
                self.log("🔴 Serial connection lost.");
                self.status = "Serial disconnected".into();
                if was_auto {
                    self.auto_reconnect = true; // re-enable for reconnect
                    self.last_reconnect = Some(Instant::now());
                }
                return;
            }
        }

        if let Some(monitor) = &self.serial_monitor {
            let events = monitor.try_read();
            for event in events {
                match event {
                    serial::SerialEvent::Data(chunk) => {
                        if !self.paused_serial {
                            self.serial_output.push_str(&chunk);
                            
                            // Auto-trim buffer (maintain ~20,000 chars)
                            if self.serial_output.len() > 20_000 {
                                let trim_to = self.serial_output.len() - 15_000;
                                if let Some(newline_pos) = self.serial_output[trim_to..].find('\n') {
                                    self.serial_output = self.serial_output[trim_to + newline_pos + 1..].to_string();
                                } else {
                                    self.serial_output = self.serial_output[trim_to..].to_string();
                                }
                            }
                        }

                        // Parse sensor data when in Sensor mode
                        if self.serial_mode == SerialMode::Sensor {
                            self.serial_line_buf.push_str(&chunk);
                            while let Some(pos) = self.serial_line_buf.find('\n') {
                                let line = self.serial_line_buf[..pos].to_string();
                                self.serial_line_buf = self.serial_line_buf[pos + 1..].to_string();
                                let raw_line = line.trim().to_string();

                                if self.debug_serial {
                                    self.log(&format!("[Serial raw] {}", raw_line));
                                }

                                if let Some(values) = sensor::parse_line(&line) {
                                    if self.debug_serial {
                                        self.log(&format!(
                                            "[Serial parsed] ax={:.4}, ay={:.4}, az={:.4}, mag={:.4}",
                                            values[0], values[1], values[2], values[3]
                                        ));
                                    }

                                    if self.logger.is_recording() {
                                        let _ = self.logger.log_reading(&values);
                                    }
                                    self.handle_sensor_values(&values);
                                } else if let Some((score, status)) = ai::parse_score_line(&line) {
                                    self.handle_ai_score(score, status);
                                } else if self.debug_serial && !raw_line.is_empty() {
                                    self.log("[Serial ignored] malformed sensor line");
                                }
                            }
                        }
                    }
                    serial::SerialEvent::Log(msg) => {
                        if self.debug_serial {
                            self.log(&format!("🔍 [Serial] {}", msg));
                        }
                    }
                }
            }

            // Trim serial output buffer (keep last ~50 KB)
            if self.serial_output.len() > 100_000 {
                let cut = self.serial_output.len() - 50_000;
                if let Some(pos) = self.serial_output[cut..].find('\n') {
                    self.serial_output = self.serial_output[cut + pos + 1..].to_string();
                }
            }
        }
    }

    fn check_auto_reconnect(&mut self) {
        if !self.auto_reconnect || self.serial_monitor.is_some() || self.is_uploading {
            return;
        }
        let should_try = self
            .last_reconnect
            .map(|t| t.elapsed() >= RECONNECT_DELAY)
            .unwrap_or(true);

        if should_try {
            self.last_reconnect = Some(Instant::now());
            self.start_serial_monitor();
        }
    }

    fn check_post_upload(&mut self) {
        if let Some(target_time) = self.post_upload_reconnect_time {
            if Instant::now() >= target_time {
                self.post_upload_reconnect_time = None;
                self.refresh_ports();
                self.auto_reconnect = true; // Engage reconnect watcher cleanly
                self.start_serial_monitor();
            }
        }
    }

    fn check_auto_save(&mut self) {
        if !self.unsaved || self.project.is_none() {
            return;
        }
        if let Some(last) = self.last_edit {
            if last.elapsed() >= AUTO_SAVE_DELAY {
                self.do_auto_save();
            }
        }
    }

    fn do_auto_save(&mut self) {
        if let Some(proj) = &self.project {
            if let Err(e) = project::save_sketch(&proj.ino_path, &self.code) {
                self.log(&format!("Auto-save failed: {}", e));
            } else {
                self.unsaved = false;
                self.status = "Auto-saved".into();
            }
        }
    }

    fn handle_sensor_values(&mut self, values: &[f64]) {
        if !self.plot_frozen {
            self.plot_buffer.push_reading(values);
        }
        self.latest_values = Some(values.to_vec());

        let timestamp_s = self
            .dataset_recording_started
            .map(|start| start.elapsed().as_secs_f64())
            .unwrap_or_else(|| self.feature_history.len() as f64);

        if values.len() == 4 {
            let sample = SensorSample {
                timestamp_s,
                values: [values[0], values[1], values[2], values[3]],
            };
            if self.dataset_recording_started.is_some() {
                self.dataset.push(sample);
                if self.dataset.len() > 10_000 {
                    let overflow = self.dataset.len() - 10_000;
                    self.dataset.drain(0..overflow);
                }
            }
        }

        if let Some(mut snapshot) = self.feature_engine.push(values) {
            snapshot.timestamp_s = timestamp_s;
            if !self.plot_frozen {
                self.feature_plot_buffer.push_reading(&snapshot.values);
            }
            self.latest_features = Some(snapshot.clone());
            self.feature_history.push(snapshot.clone());
            if self.feature_history.len() > 1000 {
                let overflow = self.feature_history.len() - 1000;
                self.feature_history.drain(0..overflow);
            }

            if self.training_active {
                self.training_features.push(snapshot.clone());
            }

            if self.detection_enabled {
                if let Some(model) = &self.baseline_model {
                    let score = model.score(&snapshot.values);
                    let status = model.status(score).to_string();
                    self.handle_ai_score(score, status);
                }
            }
        }
    }

    fn handle_ai_score(&mut self, score: f64, status: String) {
        self.ai_score = Some(score);
        self.ai_status = status;
        if !self.plot_frozen {
            self.score_plot_buffer.push_reading(&[score]);
        }
    }

    // ── Helpers ──────────────────────────────────────────────────────────────

    fn selected_port_name(&self) -> Option<&str> {
        self.selected_port
            .and_then(|i| self.ports.get(i))
            .map(|p| p.name.as_str())
    }

    fn selected_fqbn(&self) -> &str {
        BOARDS[self.selected_board].1
    }

    /// Ensure code is saved to a proper Arduino project. Returns the project dir path.
    fn ensure_project_saved(&mut self) -> Option<PathBuf> {
        if let Some(proj) = &mut self.project {
            let structure_msg = match proj.ensure_structure() {
                Ok(msg) => msg,
                Err(e) => {
                    self.log(&format!("✗ {}", e));
                    self.status = "Missing sketch".into();
                    return None;
                }
            };

            if self.unsaved || !proj.ino_path.exists() {
                if let Err(e) = project::save_sketch(&proj.ino_path, &self.code) {
                    self.log(&format!("Save error: {}", e));
                    return None;
                }
                self.unsaved = false;
            }
            let dir = proj.dir.clone();
            if let Some(msg) = structure_msg {
                self.log(&format!("⚠ {}", msg));
            }
            return Some(dir);
        }
        // No project — show dialog
        self.show_new_project_dialog = true;
        self.log("Save your sketch as a project first.");
        None
    }

    // ── Actions ──────────────────────────────────────────────────────────────

    fn do_compile(&mut self, auto_upload: bool) {
        if self.is_compiling || self.is_uploading || !self.cli_available { return; }

        self.stop_serial_for_operation();
        let Some(dir) = self.ensure_project_saved() else { return; };

        self.suggested_libraries.clear();

        self.auto_upload = auto_upload;
        let (tx, rx) = mpsc::channel();
        self.console_rx = Some(rx);
        self.is_compiling = true;
        self.center_tab = CenterTab::Monitor;
        arduino_cli::compile(self.selected_fqbn(), &dir, tx);
    }

    fn do_upload(&mut self) {
        if self.is_compiling || self.is_uploading || !self.cli_available { return; }

        let Some(port) = self.selected_port_name().map(|s| s.to_string()) else {
            self.log("⚠ No port selected.");
            return;
        };

        self.stop_serial_for_operation();

        let Some(dir) = self.ensure_project_saved() else { return; };

        let (tx, rx) = mpsc::channel();
        self.console_rx = Some(rx);
        self.is_uploading = true;
        self.reconnect_after_upload = true;
        self.center_tab = CenterTab::Monitor;
        arduino_cli::upload(&port, self.selected_fqbn(), &dir, tx);
    }

    fn do_upload_and_monitor(&mut self) {
        self.auto_monitor = true;
        self.reconnect_after_upload = true;
        self.do_upload();
    }

    fn do_install_core(&mut self) {
        if self.is_compiling || self.is_uploading || !self.cli_available { return; }

        let core = arduino_cli::core_from_fqbn(self.selected_fqbn());
        let (tx, rx) = mpsc::channel();
        self.console_rx = Some(rx);
        self.is_compiling = true;
        self.center_tab = CenterTab::Monitor;
        arduino_cli::install_core(&core, tx);
    }

    fn start_dataset_recording(&mut self) {
        self.serial_mode = SerialMode::Sensor;
        self.dataset.clear();
        self.dataset_recording_started = Some(Instant::now());
        self.status = "Dataset recording".into();
        self.log("Dataset recording started.");
    }

    fn stop_dataset_recording(&mut self) {
        self.dataset_recording_started = None;
        self.status = format!("Dataset captured: {} samples", self.dataset.len());
        self.log(&self.status.clone());
    }

    fn save_dataset_csv(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("CSV", &["csv"])
            .set_file_name("nanoforge_dataset.csv")
            .save_file()
        else {
            return;
        };

        let mut csv = String::from(SensorSample::csv_header());
        for sample in &self.dataset {
            csv.push_str(&sample.to_csv_line());
        }

        match fs::write(&path, csv) {
            Ok(()) => self.log(&format!("Dataset saved: {}", path.display())),
            Err(e) => self.log(&format!("Dataset save failed: {}", e)),
        }
    }

    fn export_plot_csv(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("CSV", &["csv"])
            .set_file_name("nanoforge_plot_snapshot.csv")
            .save_file()
        else {
            return;
        };

        let mut csv = String::from("sample");
        for ch in &self.plot_buffer.channels {
            csv.push(',');
            csv.push_str(&ch.name);
        }
        for ch in &self.feature_plot_buffer.channels {
            csv.push(',');
            csv.push_str(&ch.name);
        }
        csv.push_str(",score\n");

        let raw_len = self
            .plot_buffer
            .channels
            .iter()
            .map(|ch| ch.values.len())
            .max()
            .unwrap_or(0);
        let feature_len = self
            .feature_plot_buffer
            .channels
            .iter()
            .map(|ch| ch.values.len())
            .max()
            .unwrap_or(0);
        let score_len = self
            .score_plot_buffer
            .channels
            .iter()
            .map(|ch| ch.values.len())
            .max()
            .unwrap_or(0);
        let rows = raw_len.max(feature_len).max(score_len);

        for i in 0..rows {
            csv.push_str(&i.to_string());
            for ch in &self.plot_buffer.channels {
                csv.push(',');
                if let Some(value) = ch.values.get(i) {
                    csv.push_str(&format!("{:.6}", value));
                }
            }
            for ch in &self.feature_plot_buffer.channels {
                csv.push(',');
                if let Some(value) = ch.values.get(i) {
                    csv.push_str(&format!("{:.6}", value));
                }
            }
            csv.push(',');
            if let Some(ch) = self.score_plot_buffer.channels.first() {
                if let Some(value) = ch.values.get(i) {
                    csv.push_str(&format!("{:.6}", value));
                }
            }
            csv.push('\n');
        }

        match fs::write(&path, csv) {
            Ok(()) => self.log(&format!("Plot snapshot exported: {}", path.display())),
            Err(e) => self.log(&format!("Plot export failed: {}", e)),
        }
    }

    fn start_training(&mut self) {
        self.serial_mode = SerialMode::Sensor;
        self.training_features.clear();
        self.training_active = true;
        self.detection_enabled = false;
        self.training_start = Some(Instant::now());
        self.status = "Training baseline...".into();
        self.log("Training started. Move the device in NORMAL conditions.");
    }

    fn stop_training(&mut self) {
        self.training_active = false;
        self.training_start = None;
        let mut model = match ai::train_baseline(&self.training_features, "NanoForge baseline") {
            Some(m) => m,
            None => {
                self.log("✗ Training failed: Needs more data (at least 128 sensor samples).");
                return;
            }
        };

        // Variance / Static Check
        let total_std: f64 = model.feature_std.iter().take(4).sum();
        if total_std < 0.05 {
            self.log("⚠ Warning: Training data is very static. Anomaly detection might be overly sensitive.");
            self.log("💡 Tip: Move the device naturally during the 10s training window.");
        }

        // Apply current UI sensitivity to the new model
        model.sensitivity = self.ai_sensitivity;

        let path = self.model_path.clone().unwrap_or_else(default_model_path);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        match model.save(&path) {
            Ok(()) => {
                self.log(&format!("Model saved: {}", path.display()));
                self.model_path = Some(path);
                self.baseline_model = Some(model);
                self.detection_enabled = true;
                self.status = "Baseline model ready".into();
            }
            Err(e) => self.log(&e),
        }
    }

    fn load_model(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("NanoForge Model", &["json"])
            .pick_file()
        else {
            return;
        };

        match BaselineModel::load(&path) {
            Ok(model) => {
                self.log(&format!("Model loaded: {}", path.display()));
                self.model_path = Some(path);
                self.baseline_model = Some(model);
                self.detection_enabled = true;
                self.status = "Model loaded".into();
            }
            Err(e) => self.log(&e),
        }
    }

    fn import_tflite_model(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("TensorFlow Lite", &["tflite"])
            .pick_file()
        else {
            return;
        };

        match ImportedModel::from_tflite(path.clone()) {
            Ok(model) => {
                let header_path = path.with_extension("h");
                match fs::write(&header_path, model.c_array()) {
                    Ok(()) => self.log(&format!("Model converted: {}", header_path.display())),
                    Err(e) => self.log(&format!("Model converted in memory, header write failed: {}", e)),
                }
                self.imported_model = Some(model);
                self.status = "TFLite model imported".into();
            }
            Err(e) => self.log(&e),
        }
    }

    fn deploy_model_to_device(&mut self) {
        let sketch = ai::deployment_sketch(self.baseline_model.as_ref(), self.imported_model.as_ref());
        self.code = sketch;
        self.unsaved = true;
        self.last_edit = Some(Instant::now());
        self.serial_mode = SerialMode::Sensor;
        self.auto_monitor = true;
        self.center_tab = CenterTab::Ai;
        self.log("Deployment sketch generated. Compile & upload started.");
        self.do_compile(true);
    }

    fn deploy_and_monitor(&mut self) {
        if self.baseline_model.is_some() || self.imported_model.is_some() {
            self.deploy_model_to_device();
        } else {
            self.auto_monitor = true;
            self.serial_mode = SerialMode::Sensor;
            self.do_compile(true);
        }
    }

    fn start_serial_monitor(&mut self) {
        if let Some(mon) = self.serial_monitor.take() {
            mon.close();
        }

        let Some(port) = self.selected_port_name().map(|s| s.to_string()) else {
            self.log("⚠ No port selected.");
            return;
        };
        let baud = BAUD_RATES[self.selected_baud];

        let (tx, rx) = mpsc::channel();
        self.serial_conn_rx = Some(rx);
        self.status = format!("Connecting to {}...", port);

        std::thread::spawn(move || {
            let res = crate::serial::SerialMonitor::open(&port, baud);
            let _ = tx.send(res);
        });
    }

    fn stop_serial_monitor(&mut self) {
        if let Some(mon) = self.serial_monitor.take() {
            mon.close();
            self.auto_reconnect = false;
            self.log("Serial monitor closed.");
        }
    }

    fn stop_serial_for_operation(&mut self) {
        if self.serial_monitor.is_some() || self.auto_monitor {
            self.reconnect_after_upload = true;
        }
        if let Some(mon) = self.serial_monitor.take() {
            mon.close();
            self.auto_reconnect = false;
            self.log("🟢 Serial monitor signaling close...");
        }
    }

    fn refresh_ports(&mut self) {
        self.ports = serial::scan_ports();
        if let Some(idx) = self.selected_port {
            if idx >= self.ports.len() { self.selected_port = None; }
        }
        if self.selected_port.is_none() {
            self.selected_port = self.ports.iter()
                .position(|p| p.board.as_deref() == Some("Arduino Nano 33 BLE"));
        }
        self.log(&format!("🔄 {} port(s) found", self.ports.len()));
    }

    // ── Panel Rendering ─────────────────────────────────────────────────────

    fn render_cli_warning(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("cli_warn").show(ctx, |ui| {
            egui::Frame::NONE
                .fill(egui::Color32::from_rgb(80, 40, 10))
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("⚠").size(18.0).color(egui::Color32::YELLOW));
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("Arduino CLI Not Found").strong().color(egui::Color32::WHITE));
                            ui.label(egui::RichText::new(
                                "Install arduino-cli and add it to PATH. Compile/upload disabled."
                            ).color(egui::Color32::from_rgb(220, 200, 160)));
                            ui.hyperlink_to("→ Installation guide", "https://arduino.github.io/arduino-cli/installation/");
                        });
                    });
                });
        });
    }

    fn render_top_panel(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            egui::Frame::NONE.inner_margin(egui::Margin::same(6)).show(ui, |ui| {
                // Row 1: Board, Port, Baud, Refresh, Build actions
                ui.horizontal(|ui| {
                    // Board
                    ui.label(egui::RichText::new("Board:").small().color(egui::Color32::LIGHT_GRAY));
                    egui::ComboBox::from_id_salt("board")
                        .width(180.0)
                        .selected_text(BOARDS[self.selected_board].0)
                        .show_ui(ui, |ui| {
                            for (i, (name, _)) in BOARDS.iter().enumerate() {
                                ui.selectable_value(&mut self.selected_board, i, *name);
                            }
                        });

                    // Port
                    ui.label(egui::RichText::new("Port:").small().color(egui::Color32::LIGHT_GRAY));
                    let port_text = self.selected_port
                        .and_then(|i| self.ports.get(i))
                        .map(|p| if let Some(b) = &p.board { format!("{} ({})", p.name, b) } else { p.name.clone() })
                        .unwrap_or_else(|| "– none –".into());
                    egui::ComboBox::from_id_salt("port")
                        .width(220.0)
                        .selected_text(&port_text)
                        .show_ui(ui, |ui| {
                            for (i, p) in self.ports.iter().enumerate() {
                                let lbl = if let Some(b) = &p.board { format!("{} — {} [{}]", p.name, b, p.port_type) }
                                    else { format!("{} [{}]", p.name, p.port_type) };
                                ui.selectable_value(&mut self.selected_port, Some(i), lbl);
                            }
                        });

                    if ui.button("🔄").on_hover_text("Refresh ports").clicked() { self.refresh_ports(); }

                    // Baud
                    ui.label(egui::RichText::new("Baud:").small().color(egui::Color32::LIGHT_GRAY));
                    egui::ComboBox::from_id_salt("baud")
                        .width(75.0)
                        .selected_text(BAUD_RATES[self.selected_baud].to_string())
                        .show_ui(ui, |ui| {
                            for (i, r) in BAUD_RATES.iter().enumerate() {
                                ui.selectable_value(&mut self.selected_baud, i, r.to_string());
                            }
                        });

                    ui.separator();

                    let busy = self.is_compiling || self.is_uploading;
                    ui.add_enabled_ui(self.cli_available && !busy, |ui| {
                        if ui.button("⚙ Compile").clicked() { self.do_compile(false); }
                        if ui.button("⬆ Upload").clicked() { self.do_upload(); }
                        if ui.button("Compile & Upload").clicked() {
                            self.auto_monitor = true;
                            self.do_compile(true);
                        }
                        if ui.button("🚀 Upload & Monitor").clicked() { self.do_upload_and_monitor(); }
                        if ui.button("Deploy & Monitor").clicked() { self.deploy_and_monitor(); }
                        if ui.button("📦 Install Core").clicked() { self.do_install_core(); }

                        ui.separator();
                        ui.label(egui::RichText::new("Font:").small().color(egui::Color32::LIGHT_GRAY));
                        egui::ComboBox::from_id_salt("ui_scale")
                            .width(80.0)
                            .selected_text(if self.ui_scale > 1.4 { "Large" } else if self.ui_scale > 1.1 { "Medium" } else { "Small" })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.ui_scale, 1.0, "Small");
                                ui.selectable_value(&mut self.ui_scale, 1.2, "Medium");
                                ui.selectable_value(&mut self.ui_scale, 1.5, "Large");
                            });
                    });
                });

                // Row 2: Project info + connection indicator
                ui.horizontal(|ui| {
                    // File operations
                    if ui.button("📄 New").clicked() {
                        self.show_new_project_dialog = true;
                        self.new_project_name.clear();
                    }
                    if ui.button("📂 Open").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Arduino Sketch", &["ino"])
                            .pick_file()
                        {
                            match Project::from_ino_path(&path) {
                                Ok((proj, fix_msg)) => {
                                    match project::open_sketch(&proj.ino_path) {
                                        Ok(content) => {
                                            self.code = content;
                                            if let Some(msg) = fix_msg {
                                                self.log(&format!("⚠ {}", msg));
                                            }
                                            self.log(&format!("Opened: {} ({})", proj.name, proj.dir.display()));
                                            self.project = Some(proj);
                                            self.unsaved = false;
                                        }
                                        Err(e) => self.log(&format!("✗ {}", e)),
                                    }
                                }
                                Err(e) => self.log(&format!("✗ {}", e)),
                            }
                        }
                    }
                    if ui.button("💾 Save").clicked() { let _ = self.ensure_project_saved(); }

                    ui.separator();

                    // Project info
                    if let Some(proj) = &self.project {
                        ui.label(egui::RichText::new(&proj.name).strong().color(egui::Color32::WHITE));
                        ui.label(egui::RichText::new(proj.dir.to_string_lossy().as_ref()).small().color(egui::Color32::GRAY));
                    } else {
                        ui.label(egui::RichText::new("No Project").color(egui::Color32::GRAY));
                    }
                });
            });
        });
    }

    fn render_bottom_panel(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("statusbar")
            .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(28, 28, 30)))
            .exact_height(24.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(8.0);
                    
                    let mon_open = self.serial_monitor.is_some();
                    let conn_text = if mon_open { "● Online" } else { "● Offline" };
                    let conn_color = if mon_open { egui::Color32::from_rgb(80, 220, 100) } else { egui::Color32::from_rgb(100, 100, 100) };
                    ui.label(egui::RichText::new(conn_text).color(conn_color).small());

                    if let Some(port) = self.selected_port_name() {
                        ui.label(egui::RichText::new(format!("| Port: {}", port)).small().color(egui::Color32::GRAY));
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(8.0);
                        ui.label(egui::RichText::new(&self.status).small().italics().color(egui::Color32::GRAY));
                        if self.is_uploading {
                            ui.label(egui::RichText::new("Uploading...").small().color(egui::Color32::YELLOW));
                        }
                        if self.is_compiling {
                            ui.label(egui::RichText::new("Compiling...").small().color(egui::Color32::from_rgb(100, 180, 255)));
                        }
                    });
                });
            });
    }

    fn render_editor_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("editor_panel")
            .default_width(320.0)
            .min_width(150.0)
            .max_width(900.0)
            .resizable(true)
            .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(28, 28, 30)))
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.heading(egui::RichText::new("EDITOR").size(11.0).color(egui::Color32::GRAY));
                });
                ui.separator();

                let editor_font_size = 12.0; 
                let mut layouter = |ui: &egui::Ui, text: &str, wrap_width: f32| {
                    editor::arduino_layouter(ui, text, wrap_width, editor_font_size)
                };

                egui::ScrollArea::vertical().id_salt("editor_scroller").show(ui, |ui| {
                    let resp = ui.add(
                        egui::TextEdit::multiline(&mut self.code)
                            .desired_width(f32::INFINITY)
                            .lock_focus(true)
                            .font(egui::FontId::monospace(12.0))
                            .layouter(&mut layouter),
                    );

                    if resp.changed() {
                        self.unsaved = true;
                        self.last_edit = Some(std::time::Instant::now());
                    }
                });
            });
    }

    fn render_serial_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("serial_monitor_panel")
            .default_width(320.0)
            .min_width(220.0)
            .resizable(true)
            .frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(28, 28, 30)))
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.heading(egui::RichText::new("SERIAL MONITOR").size(11.0).color(egui::Color32::GRAY));
                });
                ui.separator();
                self.render_serial_controls(ui);
                ui.separator();
                self.render_serial_display(ui);
            });
    }

    fn render_serial_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            let is_open = self.serial_monitor.is_some();
            let is_connecting = self.serial_conn_rx.is_some();
            let busy = self.is_uploading;

            ui.add_enabled_ui(!busy && !is_connecting, |ui| {
                if !is_open {
                    if ui.button("▶ Connect").clicked() {
                        self.start_serial_monitor();
                    }
                } else if ui.button("⏹ Disconnect").clicked() {
                    self.stop_serial_monitor();
                }
            });

            if is_connecting {
                ui.spinner();
            }

            ui.checkbox(&mut self.auto_reconnect, "Auto").on_hover_text("Auto-reconnect on loss");
            ui.checkbox(&mut self.paused_serial, "Pause").on_hover_text("Stop scrolling/updates");
            
            if ui.button("Clear").clicked() {
                self.serial_output.clear();
            }
        });

        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.serial_mode, SerialMode::Raw, "Raw");
            ui.selectable_value(&mut self.serial_mode, SerialMode::Sensor, "Sensor");
        });
    }

    fn render_serial_display(&mut self, ui: &mut egui::Ui) {
        let input_height = 28.0;
        let scroll_height = (ui.available_height() - input_height - 10.0).max(50.0);

        egui::ScrollArea::vertical()
            .id_salt("serial_scroll_area")
            .auto_shrink([false, false])
            .stick_to_bottom(!self.paused_serial)
            .max_height(scroll_height)
            .show(ui, |ui| {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&self.serial_output)
                            .monospace()
                            .size(13.0)
                            .color(egui::Color32::from_rgb(0, 230, 118)),
                    )
                    .wrap_mode(egui::TextWrapMode::Extend),
                );
            });

        ui.add_space(4.0);

        ui.horizontal(|ui| {
            let has_mon = self.serial_monitor.is_some();
            let resp = ui.add_enabled(
                has_mon,
                egui::TextEdit::singleline(&mut self.serial_input)
                    .desired_width(ui.available_width() - 45.0)
                    .hint_text("Send command…"),
            );

            let send = ui.button("↵").on_hover_text("Send (Enter)").clicked();
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

            if (send || enter) && !self.serial_input.is_empty() {
                if let Some(mon) = &self.serial_monitor {
                    let msg = format!("{}\n", self.serial_input);
                    mon.send(&msg);
                    self.serial_output.push_str(&format!("> {}\n", self.serial_input));
                    self.serial_input.clear();
                }
                resp.request_focus();
            }
        });
    }

    fn render_console_panel(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("console_panel")
            .default_height(120.0)
            .min_height(60.0)
            .resizable(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.heading("Build Console");
                    if ui.button("Clear").clicked() {
                        self.console_output.clear();
                    }

                    // Install button for suggested libraries
                    if !self.suggested_libraries.is_empty() {
                        ui.separator();
                        let lib_to_install = self.suggested_libraries[0].clone();
                        let btn = egui::Button::new(
                            egui::RichText::new(format!("📦 Install Missing Library: {}", lib_to_install))
                                .color(egui::Color32::WHITE)
                        ).fill(egui::Color32::from_rgb(0, 150, 255));

                        if ui.add(btn).clicked() {
                            let (tx, rx) = mpsc::channel();
                            self.console_rx = Some(rx);
                            arduino_cli::install_library(&lib_to_install, tx);
                            self.suggested_libraries.remove(0);
                        }
                    }
                });
                ui.separator();
                self.render_console_tab(ui);
            });
    }

    fn render_center_panel(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui::Color32::from_hex("#1C1C1E").unwrap()))
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.selectable_value(&mut self.center_tab, CenterTab::Plot, "📈 Plot");
                    ui.selectable_value(&mut self.center_tab, CenterTab::Data, "🗂 Data");
                    ui.selectable_value(&mut self.center_tab, CenterTab::Ai, "🧠 AI");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    match self.center_tab {
                        CenterTab::Plot => {
                            ui.checkbox(&mut self.plot_frozen, "Freeze");
                            if ui.small_button("Export Plot CSV").clicked() {
                                self.export_plot_csv();
                            }
                            if ui.small_button("Clear Plot").clicked() {
                                self.plot_buffer.clear();
                                self.feature_plot_buffer.clear();
                                self.score_plot_buffer.clear();
                            }
                            for ch in &mut self.plot_buffer.channels {
                                let label = egui::RichText::new(&ch.name).color(ch.color).small();
                                ui.checkbox(&mut ch.visible, label);
                            }
                        }
                        CenterTab::Data => {
                            ui.label(egui::RichText::new(format!("{} samples", self.dataset.len())).small());
                        }
                        CenterTab::Ai => {
                            let ready = self.baseline_model.is_some() || self.imported_model.is_some();
                            let color = if ready { egui::Color32::from_rgb(80, 220, 100) } else { egui::Color32::YELLOW };
                            ui.label(egui::RichText::new(if ready { "Model ready" } else { "No model" }).small().color(color));
                        }
                        _ => {}
                    }
                });
            });

            ui.add_space(4.0);
            ui.separator();

            match self.center_tab {
                CenterTab::Plot => self.render_plotter_tab(ui),
                CenterTab::Data => self.render_data_tab(ui),
                CenterTab::Ai => self.render_ai_tab(ui),
                _ => { self.center_tab = CenterTab::Plot; }
            }
        });
    }
    fn render_code_tab(&mut self, _ui: &mut egui::Ui) {}
    fn render_monitor_tab(&mut self, _ui: &mut egui::Ui) {}
    fn render_console_tab(&self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("console_scroll_area")
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for line in &self.console_output {
                    let is_error = line.starts_with("ERR:") || line.starts_with("✗") || line.contains("fatal error:");
                    let is_warn = line.starts_with("WARN:");

                    let color = if is_error {
                        egui::Color32::from_rgb(255, 100, 100)
                    } else if is_warn {
                        egui::Color32::from_rgb(255, 200, 50)
                    } else if line.starts_with("✓") {
                        egui::Color32::from_rgb(80, 220, 100)
                    } else if line.starts_with("⚠") {
                        egui::Color32::YELLOW
                    } else if line.starts_with("⚙") || line.starts_with("⬆")
                        || line.starts_with("📦") || line.starts_with("🟢")
                        || line.starts_with("🔄") || line.starts_with("→")
                        || line.starts_with("💡")
                    {
                        egui::Color32::from_rgb(100, 180, 255)
                    } else {
                        egui::Color32::from_rgb(180, 180, 180)
                    };

                    if is_error {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.painter().rect_filled(ui.available_rect_before_wrap(), 2.0, egui::Color32::from_rgba_premultiplied(255, 0, 0, 15));
                            ui.label(egui::RichText::new(line).monospace().color(color).size((self.font_size() - 2.0).max(12.0)));
                        });
                    } else {
                        ui.label(egui::RichText::new(line).monospace().color(color).size((self.font_size() - 2.0).max(12.0)));
                    }
                }
            });
    }

    fn render_plotter_tab(&self, ui: &mut egui::Ui) {
        if self.serial_mode != SerialMode::Sensor {
            ui.centered_and_justified(|ui| {
                ui.label(
                    egui::RichText::new("Switch to Sensor Mode to see live data")
                        .size(16.0)
                        .color(egui::Color32::GRAY),
                );
            });
            return;
        }

        ui.columns(3, |cols| {
            cols[0].heading("Raw signals");
            self.plot_buffer.render_with_id(&mut cols[0], "raw_signal_plot");
            cols[1].heading("Features");
            self.feature_plot_buffer.render_with_id(&mut cols[1], "feature_plot");
            cols[2].heading("AI score");
            self.score_plot_buffer.render_with_id(&mut cols[2], "score_plot");
        });
    }

    #[allow(dead_code)]
    fn render_sensors_tab(&self, ui: &mut egui::Ui) {
        if self.serial_mode != SerialMode::Sensor {
            ui.centered_and_justified(|ui| {
                ui.label(
                    egui::RichText::new("Switch to Sensor Mode to see live data")
                        .size(16.0)
                        .color(egui::Color32::GRAY),
                );
            });
            return;
        }

        ui.heading("Live Sensor Values");
        ui.add_space(8.0);

        if let Some(values) = &self.latest_values {
            egui::Grid::new("sensor_grid")
                .striped(true)
                .min_col_width(100.0)
                .show(ui, |ui| {
                    ui.label(egui::RichText::new("Channel").strong());
                    ui.label(egui::RichText::new("Value").strong());
                    ui.end_row();

                    for (i, val) in values.iter().enumerate() {
                        let name = sensor::CHANNEL_NAMES.get(i)
                            .unwrap_or(&"?");
                        let (r, g, b) = sensor::CHANNEL_COLORS.get(i)
                            .copied()
                            .unwrap_or((200, 200, 200));
                        let color = egui::Color32::from_rgb(r, g, b);

                        ui.label(egui::RichText::new(*name).color(color).strong());
                        ui.label(
                            egui::RichText::new(format!("{:.4}", val))
                                .monospace()
                                .size(18.0)
                                .color(egui::Color32::WHITE),
                        );
                        ui.end_row();
                    }
                });
        } else {
            ui.label(
                egui::RichText::new("Waiting for sensor data…")
                    .color(egui::Color32::GRAY),
            );
            ui.label(
                egui::RichText::new("Expected format: ax,ay,az,mag (comma-separated floats)")
                    .small()
                    .color(egui::Color32::from_rgb(120, 120, 120)),
            );
        }

        // Sample count
        ui.add_space(16.0);
        let total = self.plot_buffer.channels.first()
            .map(|ch| ch.values.len())
            .unwrap_or(0);
        ui.label(
            egui::RichText::new(format!("Samples in buffer: {} / {}", total, crate::plotter::MAX_SAMPLES))
                .small()
                .color(egui::Color32::GRAY),
        );
    }

    fn render_data_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let recording = self.dataset_recording_started.is_some();
            if !recording {
                if ui.button("Start Recording").clicked() {
                    self.start_dataset_recording();
                }
            } else if ui.button("Stop Recording").clicked() {
                self.stop_dataset_recording();
            }
            if ui.button("Save as CSV").clicked() {
                self.save_dataset_csv();
            }
            if ui.button("Clear Dataset").clicked() {
                self.dataset.clear();
            }
            if recording {
                ui.label(egui::RichText::new("Recording").color(egui::Color32::from_rgb(255, 100, 100)));
            }
        });

        ui.separator();
        ui.heading("Dataset Preview");
        egui::ScrollArea::vertical()
            .id_salt("dataset_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new("dataset_preview_grid")
                    .striped(true)
                    .min_col_width(90.0)
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("timestamp").strong());
                        ui.label(egui::RichText::new("ax").strong());
                        ui.label(egui::RichText::new("ay").strong());
                        ui.label(egui::RichText::new("az").strong());
                        ui.label(egui::RichText::new("mag").strong());
                        ui.end_row();

                        for sample in self.dataset.iter().rev().take(200) {
                            ui.label(format!("{:.3}", sample.timestamp_s));
                            for value in sample.values {
                                ui.label(format!("{:.5}", value));
                            }
                            ui.end_row();
                        }
                    });
            });
    }

    fn render_ai_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if !self.training_active {
                let btn = egui::Button::new(
                    egui::RichText::new("🚀 Start Training")
                        .color(egui::Color32::WHITE)
                ).fill(egui::Color32::from_rgb(0, 122, 255));
                
                if ui.add(btn).clicked() {
                    self.start_training();
                }
            } else {
                let btn = egui::Button::new(
                    egui::RichText::new("⏹ Stop Training")
                        .color(egui::Color32::WHITE)
                ).fill(egui::Color32::from_rgb(255, 59, 48));

                if ui.add(btn).clicked() {
                    self.stop_training();
                }
            }

            ui.add_space(8.0);
            ui.checkbox(&mut self.detection_enabled, "Detection Mode");
            
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("📁 Load").clicked() { self.load_model(); }
                if ui.button("📥 Import TFLite").clicked() { self.import_tflite_model(); }
            });
        });

        ui.add_space(10.0);

        // Training Instructions / Timer
        if self.training_active {
            egui::Frame::none()
                .fill(egui::Color32::from_rgb(44, 44, 46))
                .inner_margin(12.0)
                .rounding(8.0)
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        let elapsed = self.training_start.map(|s| s.elapsed()).unwrap_or(Duration::ZERO);
                        let remaining = self.training_duration.as_secs_f32() - elapsed.as_secs_f32();
                        
                        if remaining <= 0.0 {
                            ui.label(egui::RichText::new("Processing Data...").strong().color(egui::Color32::YELLOW));
                        } else {
                            ui.label(egui::RichText::new(format!("TIMING: {:.1}s", remaining)).strong().color(egui::Color32::WHITE));
                            ui.add(egui::ProgressBar::new(elapsed.as_secs_f32() / self.training_duration.as_secs_f32()));
                        }
                        
                        ui.add_space(8.0);
                        ui.label(egui::RichText::new("Move the device in NORMAL conditions").color(egui::Color32::from_rgb(200, 200, 200)));
                        ui.label(egui::RichText::new("Ensure variance covers all standard operating ranges.").small().color(egui::Color32::GRAY));
                    });
                });
        }

        ui.add_space(10.0);
        
        // Model Controls
        if self.baseline_model.is_some() {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label("Sensitivity:");
                    if ui.add(egui::Slider::new(&mut self.ai_sensitivity, 0.1..=10.0).text(" (Low ↔ High)")).changed() {
                        if let Some(model) = &mut self.baseline_model {
                            model.sensitivity = self.ai_sensitivity;
                        }
                    }
                });
                
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button("🔧 Deploy Model to Device").clicked() {
                        self.deploy_model_to_device();
                    }
                    if ui.button("🚀 Deploy & Monitor").clicked() {
                        self.deploy_and_monitor();
                    }
                });
            });
        }

        ui.add_space(10.0);
        
        // Debug / Diagnostic Panel
        if let (Some(model), Some(features)) = (&self.baseline_model, &self.latest_features) {
            egui::CollapsingHeader::new("🔍 AI Diagnostics")
                .default_open(true)
                .show(ui, |ui| {
                    egui::Grid::new("ai_debug_grid").show(ui, |ui| {
                        let raw_dist = model.raw_distance(&features.values);
                        let threshold = model.mean_distance + model.sensitivity * model.std_distance;
                        
                        ui.label("Raw Anomaly Distance:");
                        ui.label(egui::RichText::new(format!("{:.4}", raw_dist)).monospace().color(egui::Color32::WHITE));
                        ui.end_row();
                        
                        ui.label("Dynamic Threshold:");
                        ui.label(egui::RichText::new(format!("{:.4}", threshold)).monospace().color(egui::Color32::from_rgb(100, 180, 255)));
                        ui.end_row();
                        
                        ui.label("Z-Score:");
                        let z = (raw_dist - model.mean_distance) / model.std_distance.max(0.000001);
                        ui.label(egui::RichText::new(format!("{:.2} σ", z)).monospace().color(if z > model.sensitivity { egui::Color32::LIGHT_RED } else { egui::Color32::LIGHT_GREEN }));
                        ui.end_row();
                    });
                });
        }

        ui.add_space(10.0);
        
        // Model summary
        ui.group(|ui| {
            let model_label = self
                .baseline_model
                .as_ref()
                .map(|m| format!("Baseline: {} ({} samples)", m.name, m.samples))
                .unwrap_or_else(|| "Baseline: not trained".to_string());
            ui.label(model_label);
            
            let import_label = self
                .imported_model
                .as_ref()
                .map(|m| format!("Imported TFLite: {} ({} bytes)", m.path.display(), m.bytes.len()))
                .unwrap_or_else(|| "Imported TFLite: none".to_string());
            ui.label(import_label);
        });
    }

    fn render_new_project_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_new_project_dialog {
            return;
        }

        egui::Window::new("New Project")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label("Project Name:");
                let resp = ui.text_edit_singleline(&mut self.new_project_name);

                ui.label(
                    egui::RichText::new(format!(
                        "Will create: Documents/{0}/{0}.ino",
                        if self.new_project_name.is_empty() { "<name>" } else { &self.new_project_name }
                    ))
                    .small()
                    .color(egui::Color32::GRAY),
                );

                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    let can_create = !self.new_project_name.is_empty()
                        && self.new_project_name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-');

                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                    if ui.add_enabled(can_create, egui::Button::new("Create")).clicked() || (enter && can_create) {
                        match Project::create_new(&self.new_project_name) {
                            Ok(proj) => {
                                self.code = project::default_sketch();
                                self.log(&format!("✓ Project created: {} ({})", proj.name, proj.dir.display()));
                                self.project = Some(proj);
                                self.unsaved = false;
                                self.show_new_project_dialog = false;
                            }
                            Err(e) => self.log(&format!("✗ {}", e)),
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        self.show_new_project_dialog = false;
                    }
                });
            });
    }
}

fn default_model_path() -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("nanoforge_models")
        .join("baseline_model.json")
}

fn apply_font_size(ctx: &egui::Context, body_size: f32) {
    let mut visuals = egui::Visuals::dark();
    
    // Apple-style coloring
    visuals.panel_fill = egui::Color32::from_rgb(44, 44, 46);      // #2C2C2E
    visuals.window_fill = egui::Color32::from_rgb(28, 28, 30);     // #1C1C1E
    visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(28, 28, 30);
    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(44, 44, 46);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(72, 72, 74); // #48484A
    visuals.override_text_color = Some(egui::Color32::from_rgb(235, 235, 240)); // #EBEBF0
    
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::proportional(body_size + 4.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::proportional(13.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::proportional(13.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::proportional(11.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Monospace,
        egui::FontId::monospace(12.0),
    );
    ctx.set_style(style);
}

// ── eframe::App ──────────────────────────────────────────────────────────────

impl eframe::App for NanoForgeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        apply_font_size(ctx, self.font_size());

        // Poll background data
        self.poll_console();
        self.poll_serial_connection();
        self.poll_serial();
        self.check_auto_save();
        self.check_auto_reconnect();
        self.check_post_upload();

        // Handle auto-training timeout
        if self.training_active {
            if let Some(start) = self.training_start {
                if start.elapsed() >= self.training_duration {
                    self.stop_training();
                }
            }
        }

        // Request continuous repaint when active
        if self.is_compiling || self.is_uploading || self.serial_monitor.is_some() || self.auto_reconnect {
            ctx.request_repaint();
        }

        // Render order: top → bottom → sides → center (egui requirement)
        if !self.cli_available {
            self.render_cli_warning(ctx);
        }
        self.render_top_panel(ctx);
        self.render_bottom_panel(ctx);
        self.render_console_panel(ctx);
        self.render_editor_panel(ctx);
        self.render_serial_panel(ctx);
        self.render_center_panel(ctx);

        // Dialogs
        self.render_new_project_dialog(ctx);
    }
}
