// serial.rs — Serial port detection, monitoring, and auto-reconnect.

use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const ARDUINO_VID: u16 = 0x2341;

// ── Port Information ─────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct PortInfo {
    pub name: String,
    pub port_type: String,
    pub vid: Option<u16>,
    pub pid: Option<u16>,
    pub board: Option<String>,
    pub manufacturer: Option<String>,
}

pub fn scan_ports() -> Vec<PortInfo> {
    let ports = match serialport::available_ports() {
        Ok(p) => p,
        Err(_) => return Vec::new(),
    };

    ports
        .iter()
        .map(|p| match &p.port_type {
            serialport::SerialPortType::UsbPort(usb) => {
                let board = identify_board(usb.vid, usb.pid);
                PortInfo {
                    name: p.port_name.clone(),
                    port_type: "USB".into(),
                    vid: Some(usb.vid),
                    pid: Some(usb.pid),
                    board,
                    manufacturer: usb.manufacturer.clone(),
                }
            }
            serialport::SerialPortType::PciPort => PortInfo {
                name: p.port_name.clone(),
                port_type: "PCI".into(),
                vid: None, pid: None, board: None, manufacturer: None,
            },
            serialport::SerialPortType::BluetoothPort => PortInfo {
                name: p.port_name.clone(),
                port_type: "Bluetooth".into(),
                vid: None, pid: None, board: None, manufacturer: None,
            },
            serialport::SerialPortType::Unknown => PortInfo {
                name: p.port_name.clone(),
                port_type: "Unknown".into(),
                vid: None, pid: None, board: None, manufacturer: None,
            },
        })
        .collect()
}

fn identify_board(vid: u16, pid: u16) -> Option<String> {
    if vid == ARDUINO_VID {
        match pid {
            0x805A | 0x005A => Some("Arduino Nano 33 BLE".into()),
            0x8054 => Some("Arduino Nano 33 IoT".into()),
            0x0043 | 0x0001 => Some("Arduino Uno".into()),
            0x0042 | 0x0010 => Some("Arduino Mega 2560".into()),
            0x0243 => Some("Arduino Nano (USB)".into()),
            _ => Some(format!("Arduino (PID: 0x{:04X})", pid)),
        }
    } else {
        None
    }
}

// ── Bootloader Detection ─────────────────────────────────────────────────────

/// Triggers the Nano 33 BLE bootloader by opening the port at 1200 baud.
pub fn trigger_bootloader(port_name: &str) -> Result<(), String> {
    // Opening at 1200 baud is the "magic touch" that triggers the bootloader reset.
    let _ = serialport::new(port_name, 1200)
        .timeout(Duration::from_millis(500))
        .open()
        .map_err(|e| format!("Failed to touch {}: {}", port_name, e))?;
    
    // Most boards need a moment to actually reset after the touch.
    thread::sleep(Duration::from_millis(500));
    Ok(())
}

/// Polls for a new serial port appearing after a reset.
/// Returns the name of the new port if found.
pub fn wait_for_bootloader(original_ports: &[String], timeout: Duration) -> Option<String> {
    let start = Instant::now();
    while start.elapsed() < timeout {
        let current_ports = scan_ports();
        
        // Find a port that wasn't in the original list
        for p in &current_ports {
            if !original_ports.contains(&p.name) {
                return Some(p.name.clone());
            }
        }
        
        thread::sleep(Duration::from_millis(250));
    }
    None
}

// ── Serial Monitor ───────────────────────────────────────────────────────────

pub enum SerialEvent {
    Data(String),
    Log(String),
}

enum SerialCmd {
    Send(String),
    Close,
}

/// A running serial monitor with reader/writer threads.
pub struct SerialMonitor {
    cmd_tx: mpsc::Sender<SerialCmd>,
    data_rx: mpsc::Receiver<SerialEvent>,
    shutdown: Arc<AtomicBool>,
    connected: Arc<AtomicBool>,
}

impl SerialMonitor {
    /// Open a port and start background threads.
    pub fn open(port_name: &str, baud_rate: u32) -> Result<Self, String> {
        let (cmd_tx, cmd_rx) = mpsc::channel::<SerialCmd>();
        let (data_tx, data_rx) = mpsc::channel::<SerialEvent>();
        let shutdown = Arc::new(AtomicBool::new(false));
        let connected = Arc::new(AtomicBool::new(true));

        let mut port = serialport::new(port_name, baud_rate)
            .timeout(Duration::from_millis(100))
            .open()
            .map_err(|e| format!("Failed to open {}: {}", port_name, e))?;

        // DTR Toggle: Initializes connection state cleanly like PuTTY
        let _ = port.write_data_terminal_ready(true);

        let mut write_port = port
            .try_clone()
            .map_err(|e| format!("Clone failed: {}", e))?;

        // Reader thread
        let shutdown_r = shutdown.clone();
        let connected_r = connected.clone();
        let port_name_clone = port_name.to_string();
        thread::spawn(move || {
            let mut port = port;
            let mut buf = [0u8; 1024];
            let _ = data_tx.send(SerialEvent::Log(format!("Port opened: {}", port_name_clone)));

            while !shutdown_r.load(Ordering::Relaxed) {
                match port.read(&mut buf) {
                    Ok(n) if n > 0 => {
                        let _ = data_tx.send(SerialEvent::Log(format!("Bytes received: {}", n)));
                        let text = String::from_utf8_lossy(&buf[..n]).to_string();
                        if data_tx.send(SerialEvent::Data(text)).is_err() {
                            break;
                        }
                    }
                    Ok(_) => {}
                    Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => {
                        // Suppressed to avoid log flooding
                    }
                    Err(e) => {
                        let _ = data_tx.send(SerialEvent::Log(format!("Read error: {}", e)));
                        connected_r.store(false, Ordering::Relaxed);
                        break;
                    }
                }
            }
            let _ = data_tx.send(SerialEvent::Log(format!("Port closed: {}", port_name_clone)));
        });

        // Writer thread
        let shutdown_w = shutdown.clone();
        thread::spawn(move || {
            while !shutdown_w.load(Ordering::Relaxed) {
                match cmd_rx.recv_timeout(Duration::from_millis(100)) {
                    Ok(SerialCmd::Send(data)) => {
                        let _ = write_port.write_all(data.as_bytes());
                    }
                    Ok(SerialCmd::Close) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
        });

        Ok(SerialMonitor {
            cmd_tx,
            data_rx,
            shutdown,
            connected,
        })
    }

    pub fn send(&self, data: &str) {
        let _ = self.cmd_tx.send(SerialCmd::Send(data.to_string()));
    }

    pub fn close(&self) {
        self.shutdown.store(true, Ordering::Relaxed);
        let _ = self.cmd_tx.send(SerialCmd::Close);
    }

    /// Check if the underlying port is still connected.
    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::Relaxed)
    }

    /// Non-blocking: drain all available data from the reader.
    pub fn try_read(&self) -> Vec<SerialEvent> {
        let mut chunks = Vec::new();
        while let Ok(data) = self.data_rx.try_recv() {
            chunks.push(data);
        }
        chunks
    }
}
