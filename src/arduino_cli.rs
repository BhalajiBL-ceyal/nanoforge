// arduino_cli.rs — Arduino CLI subprocess wrapper.
// Handles detection, compilation, upload, and core installation.
// All long-running operations run in background threads.

use std::io::BufRead;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::serial;

#[derive(Clone, Debug)]
pub enum ConsoleMessage {
    Stdout(String),
    Stderr(String),
    Status(String),
    Done { success: bool },
}

#[allow(dead_code)]
pub struct CliStatus {
    pub available: bool,
    pub version: String,
    pub error: Option<String>,
}

// ── Detection ────────────────────────────────────────────────────────────────

pub fn check_cli() -> CliStatus {
    match Command::new("arduino-cli").arg("version").output() {
        Ok(output) if output.status.success() => {
            let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
            CliStatus { available: true, version, error: None }
        }
        Ok(output) => {
            let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
            CliStatus { available: false, version: String::new(), error: Some(err) }
        }
        Err(e) => CliStatus {
            available: false,
            version: String::new(),
            error: Some(format!("Cannot find arduino-cli: {}", e)),
        },
    }
}

/// Extract the core identifier from a FQBN.
pub fn core_from_fqbn(fqbn: &str) -> String {
    let parts: Vec<&str> = fqbn.splitn(3, ':').collect();
    if parts.len() >= 2 {
        format!("{}:{}", parts[0], parts[1])
    } else {
        fqbn.to_string()
    }
}

// ── Background runner ────────────────────────────────────────────────────────

fn run_cli(args: &[&str], tx: &mpsc::Sender<ConsoleMessage>) {
    let _ = tx.send(ConsoleMessage::Stdout(format!("arduino-cli {}", args.join(" "))));

    let mut child = match Command::new("arduino-cli")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            let _ = tx.send(ConsoleMessage::Stderr(format!("Failed to start: {}", e)));
            let _ = tx.send(ConsoleMessage::Done { success: false });
            return;
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let tx_out = tx.clone();
    let h1 = stdout.map(|pipe| {
        thread::spawn(move || {
            for line in std::io::BufReader::new(pipe).lines().map_while(Result::ok) {
                if tx_out.send(ConsoleMessage::Stdout(line)).is_err() {
                    break;
                }
            }
        })
    });

    let tx_err = tx.clone();
    let h2 = stderr.map(|pipe| {
        thread::spawn(move || {
            for line in std::io::BufReader::new(pipe).lines().map_while(Result::ok) {
                // Color-code errors and warnings from the compiler
                let msg = if line.contains("error:") || line.contains("Error") {
                    ConsoleMessage::Stderr(line)
                } else if line.contains("warning:") || line.contains("Warning") {
                    ConsoleMessage::Stderr(format!("WARN: {}", line))
                } else {
                    ConsoleMessage::Stderr(line)
                };
                if tx_err.send(msg).is_err() {
                    break;
                }
            }
        })
    });

    if let Some(h) = h1 { let _ = h.join(); }
    if let Some(h) = h2 { let _ = h.join(); }

    match child.wait() {
        Ok(s) => {
            if !s.success() {
                let action = args.first().copied().unwrap_or("command");
                let hint = if action == "upload" {
                    "Upload failure. Check board, cable, selected port, and whether another app is using the port."
                } else if action == "compile" {
                    "Compile failure. Check sketch errors and board core installation."
                } else {
                    "Arduino CLI command failed."
                };
                let _ = tx.send(ConsoleMessage::Stderr(hint.to_string()));
            }
            let _ = tx.send(ConsoleMessage::Done { success: s.success() });
        }
        Err(e) => {
            let _ = tx.send(ConsoleMessage::Stderr(format!("Process error: {}", e)));
            let _ = tx.send(ConsoleMessage::Done { success: false });
        }
    }
}

// ── Public API ───────────────────────────────────────────────────────────────

/// Compile a sketch. `project_dir` is the folder containing the .ino file.
pub fn compile(fqbn: &str, project_dir: &Path, tx: mpsc::Sender<ConsoleMessage>) {
    let fqbn = fqbn.to_string();
    let path = project_dir.to_string_lossy().to_string();
    thread::spawn(move || {
        let _ = tx.send(ConsoleMessage::Status("⚙ Compiling...".into()));
        run_cli(&["compile", "--fqbn", &fqbn, &path], &tx);
    });
}

/// Upload firmware. `project_dir` is the folder containing the .ino file.
pub fn upload(port: &str, fqbn: &str, project_dir: &Path, tx: mpsc::Sender<ConsoleMessage>) {
    let port = port.to_string();
    let fqbn = fqbn.to_string();
    let path = project_dir.to_string_lossy().to_string();

    thread::spawn(move || {
        let _ = tx.send(ConsoleMessage::Status("Preparing upload...".into()));
        
        // 1. Scan available ports BEFORE reset
        let original_ports: Vec<String> = serial::scan_ports()
            .into_iter()
            .map(|p| p.name)
            .collect();
        
        let _ = tx.send(ConsoleMessage::Stdout(format!("→ Original port: {}", port)));

        // 2. Trigger reset (1200 baud touch)
        let _ = tx.send(ConsoleMessage::Status("Resetting board...".into()));
        if let Err(e) = serial::trigger_bootloader(&port) {
            let _ = tx.send(ConsoleMessage::Stderr(format!("⚠ Reset hint: {}", e)));
        }

        // 3. Detect new port appearing (bootloader mode)
        let _ = tx.send(ConsoleMessage::Status("Waiting for bootloader...".into()));
        let bootloader_port = serial::wait_for_bootloader(&original_ports, Duration::from_secs(8));
        
        let target_port = if let Some(found_port) = bootloader_port {
            let _ = tx.send(ConsoleMessage::Stdout(format!("✓ Bootloader detected: {}", found_port)));
            found_port
        } else {
            let _ = tx.send(ConsoleMessage::Stderr("⚠ Bootloader port not found. Using original port.".into()));
            let _ = tx.send(ConsoleMessage::Stderr("💡 Search failed. Try pressing the RESET button twice.".into()));
            port
        };

        // 4. Perform upload
        let _ = tx.send(ConsoleMessage::Status(format!("⬆ Uploading to {}...", target_port)));
        run_cli(&["upload", "-p", &target_port, "--fqbn", &fqbn, &path], &tx);
    });
}

/// Install an Arduino core.
pub fn install_core(core: &str, tx: mpsc::Sender<ConsoleMessage>) {
    let core = core.to_string();
    thread::spawn(move || {
        let _ = tx.send(ConsoleMessage::Status(format!("📦 Installing {}...", core)));
        run_cli(&["core", "install", &core], &tx);
    });
}
/// Install an Arduino library.
pub fn install_library(library_name: &str, tx: mpsc::Sender<ConsoleMessage>) {
    let name = library_name.to_string();
    thread::spawn(move || {
        let _ = tx.send(ConsoleMessage::Status(format!("📦 Installing library {}...", name)));
        run_cli(&["lib", "install", &name], &tx);
    });
}
