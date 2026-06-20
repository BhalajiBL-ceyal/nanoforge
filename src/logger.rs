// logger.rs — CSV data logging for sensor readings.
// Records timestamped sensor data to a CSV file.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::time::Instant;

pub struct DataLogger {
    writer: Option<BufWriter<File>>,
    start_time: Option<Instant>,
    file_path: Option<PathBuf>,
    sample_count: usize,
}

impl DataLogger {
    pub fn new() -> Self {
        Self {
            writer: None,
            start_time: None,
            file_path: None,
            sample_count: 0,
        }
    }

    pub fn is_recording(&self) -> bool {
        self.writer.is_some()
    }

    pub fn sample_count(&self) -> usize {
        self.sample_count
    }

    #[allow(dead_code)]
    pub fn file_path(&self) -> Option<&PathBuf> {
        self.file_path.as_ref()
    }

    /// Start recording to a CSV file.
    pub fn start(&mut self, path: PathBuf, channel_names: &[&str]) -> Result<(), String> {
        let file = File::create(&path).map_err(|e| format!("Cannot create {}: {}", path.display(), e))?;
        let mut writer = BufWriter::new(file);

        let header = format!("timestamp_s,{}\n", channel_names.join(","));
        writer
            .write_all(header.as_bytes())
            .map_err(|e| e.to_string())?;

        self.writer = Some(writer);
        self.start_time = Some(Instant::now());
        self.file_path = Some(path);
        self.sample_count = 0;
        Ok(())
    }

    /// Log a single sensor reading.
    pub fn log_reading(&mut self, values: &[f64]) -> Result<(), String> {
        if let (Some(writer), Some(start)) = (&mut self.writer, &self.start_time) {
            let elapsed = start.elapsed().as_secs_f64();
            let vals: Vec<String> = values.iter().map(|v| format!("{:.6}", v)).collect();
            let line = format!("{:.6},{}\n", elapsed, vals.join(","));
            writer
                .write_all(line.as_bytes())
                .map_err(|e| e.to_string())?;
            self.sample_count += 1;
        }
        Ok(())
    }

    /// Stop recording and flush the file.
    pub fn stop(&mut self) -> Option<PathBuf> {
        if let Some(mut writer) = self.writer.take() {
            let _ = writer.flush();
        }
        self.start_time = None;
        self.file_path.take()
    }
}
