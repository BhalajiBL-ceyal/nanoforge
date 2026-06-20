// sensor.rs — Sensor data parsing and mode management.
// Parses comma-separated float values from serial lines (e.g. "ax,ay,az,mag").

/// Which display mode the serial panel uses.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SerialMode {
    Raw,
    Sensor,
}

/// Default channel names for the Nano 33 BLE Sense Rev2 IMU.
pub const CHANNEL_NAMES: &[&str] = &["ax", "ay", "az", "mag"];

/// Default channel colors (R, G, B).
pub const CHANNEL_COLORS: &[(u8, u8, u8)] = &[
    (255, 99, 71),  // tomato red
    (50, 205, 50),  // lime green
    (65, 105, 225), // royal blue
    (255, 165, 0),  // orange
    (148, 103, 189), // purple
    (255, 215, 0),  // gold
    (0, 206, 209),  // dark turquoise
    (255, 105, 180), // hot pink
];

/// Attempt to parse a line of comma-separated sensor values.
/// Expected format: ax,ay,az,mag. Malformed lines are ignored.
pub fn parse_line(line: &str) -> Option<Vec<f64>> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    
    let parts: Vec<&str> = trimmed.split(',').collect();
    // Validate exactly 4 values (ax, ay, az, mag)
    if parts.len() != 4 {
        return None;
    }

    let mut saw_number = false;
    let values: Vec<f64> = parts
        .into_iter()
        .map(|s| match s.trim().parse::<f64>() {
            Ok(value) if value.is_finite() => {
                saw_number = true;
                value
            }
            _ => 0.0,
        })
        .collect();

    if !saw_number {
        return None;
    }

    Some(values)
}
