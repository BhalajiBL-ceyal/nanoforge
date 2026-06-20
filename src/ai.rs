// ai.rs - TinyML-style feature extraction, local anomaly model, and deployment helpers.

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};

pub const WINDOW_SIZE: usize = 128;
pub const FEATURE_NAMES: &[&str] = &[
    "ax_mean", "ay_mean", "az_mean", "mag_mean",
    "ax_std", "ay_std", "az_std", "mag_std",
    "ax_rms", "ay_rms", "az_rms", "mag_rms",
    "ax_peak", "ay_peak", "az_peak", "mag_peak",
    "ax_energy", "ay_energy", "az_energy", "mag_energy",
    "ax_var", "ay_var", "az_var", "mag_var",
];

#[derive(Clone, Debug)]
pub struct SensorSample {
    pub timestamp_s: f64,
    pub values: [f64; 4],
}

impl SensorSample {
    pub fn csv_header() -> &'static str {
        "timestamp_s,ax,ay,az,mag\n"
    }

    pub fn to_csv_line(&self) -> String {
        format!(
            "{:.6},{:.6},{:.6},{:.6},{:.6}\n",
            self.timestamp_s,
            self.values[0],
            self.values[1],
            self.values[2],
            self.values[3]
        )
    }
}

#[derive(Clone, Debug)]
pub struct FeatureSnapshot {
    pub timestamp_s: f64,
    pub values: Vec<f64>,
}

#[derive(Clone, Debug)]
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
    pub fn score(&self, features: &[f64]) -> f64 {
        if features.len() != self.feature_mean.len() {
            return 0.0;
        }

        let mut dist = 0.0;
        for ((value, mean), std) in features
            .iter()
            .zip(self.feature_mean.iter())
            .zip(self.feature_std.iter())
        {
            let scale = (*std).max(0.000_001);
            dist += (value - mean).abs() / scale;
        }

        let normalized_dist = dist / features.len().max(1) as f64;
        
        // Z-score logic for anomalous distance
        let z_score = (normalized_dist - self.mean_distance) / self.std_distance.max(0.000_001);
        
        // Map to 0-100 score. z <= 0 (at or below mean) is 0%, z=threshold (sensitivity) is 100%.
        // Default sensitivity 2.0 means 2 standard deviations away is "Anomaly"
        ((z_score.max(0.0) / self.sensitivity.max(0.1)) * 100.0).clamp(0.0, 100.0)
    }

    pub fn raw_distance(&self, features: &[f64]) -> f64 {
        if features.len() != self.feature_mean.len() {
            return 0.0;
        }
        let mut dist = 0.0;
        for ((value, mean), std) in features
            .iter()
            .zip(self.feature_mean.iter())
            .zip(self.feature_std.iter())
        {
            let scale = (*std).max(0.000_001);
            dist += (value - mean).abs() / scale;
        }
        dist / features.len().max(1) as f64
    }

    pub fn status(&self, score: f64) -> &'static str {
        if score >= 70.0 { "Anomaly" } else { "Normal" }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let content = format!(
            "{{\n  \"name\": \"{}\",\n  \"mean_distance\": {:.6},\n  \"std_distance\": {:.6},\n  \"sensitivity\": {:.2},\n  \"samples\": {},\n  \"feature_mean\": [{}],\n  \"feature_std\": [{}]\n}}\n",
            escape_json(&self.name),
            self.mean_distance,
            self.std_distance,
            self.sensitivity,
            self.samples,
            join_f64(&self.feature_mean),
            join_f64(&self.feature_std)
        );
        fs::write(path, content).map_err(|e| format!("Cannot save model {}: {}", path.display(), e))
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path)
            .map_err(|e| format!("Cannot read model {}: {}", path.display(), e))?;
        let name = read_json_string(&text, "name").unwrap_or_else(|| "Baseline Model".to_string());
        let mean_distance = read_json_number(&text, "mean_distance").unwrap_or(0.0);
        let std_distance = read_json_number(&text, "std_distance").unwrap_or(0.1);
        let sensitivity = read_json_number(&text, "sensitivity").unwrap_or(2.0);
        let samples = read_json_number(&text, "samples").unwrap_or(0.0).max(0.0) as usize;
        let feature_mean = read_json_array(&text, "feature_mean");
        let feature_std = read_json_array(&text, "feature_std");

        if feature_mean.len() != FEATURE_NAMES.len() || feature_std.len() != FEATURE_NAMES.len() {
            return Err("Model feature shape does not match NanoForge feature set".to_string());
        }

        Ok(Self {
            name,
            feature_mean,
            feature_std,
            mean_distance,
            std_distance,
            sensitivity,
            samples,
        })
    }
}

#[derive(Clone, Debug)]
pub struct ImportedModel {
    pub path: PathBuf,
    pub name: String,
    pub bytes: Vec<u8>,
}

impl ImportedModel {
    pub fn from_tflite(path: PathBuf) -> Result<Self, String> {
        let bytes = fs::read(&path)
            .map_err(|e| format!("Cannot read model {}: {}", path.display(), e))?;
        if bytes.is_empty() {
            return Err("Imported model is empty".to_string());
        }
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("model")
            .to_string();
        Ok(Self { path, name, bytes })
    }

    pub fn c_array(&self) -> String {
        bytes_to_c_array(&self.name, &self.bytes)
    }
}

pub struct FeatureEngine {
    window: VecDeque<[f64; 4]>,
}

impl FeatureEngine {
    pub fn new() -> Self {
        Self {
            window: VecDeque::with_capacity(WINDOW_SIZE),
        }
    }

    pub fn push(&mut self, values: &[f64]) -> Option<FeatureSnapshot> {
        if values.len() != 4 {
            return None;
        }
        if self.window.len() >= WINDOW_SIZE {
            self.window.pop_front();
        }
        self.window
            .push_back([values[0], values[1], values[2], values[3]]);

        if self.window.len() < WINDOW_SIZE {
            return None;
        }

        Some(self.compute(0.0))
    }

    fn compute(&self, timestamp_s: f64) -> FeatureSnapshot {
        let n = self.window.len() as f64;
        let mut means = [0.0; 4];
        let mut sq = [0.0; 4];
        let mut peaks = [0.0; 4];

        for sample in &self.window {
            for i in 0..4 {
                means[i] += sample[i];
                sq[i] += sample[i] * sample[i];
                peaks[i] = f64::max(peaks[i], sample[i].abs());
            }
        }
        for mean in &mut means {
            *mean /= n;
        }

        let mut vars = [0.0; 4];
        for sample in &self.window {
            for i in 0..4 {
                let d = sample[i] - means[i];
                vars[i] += d * d;
            }
        }

        let mut values = Vec::with_capacity(FEATURE_NAMES.len());
        values.extend_from_slice(&means);
        for i in 0..4 {
            values.push((vars[i] / n).sqrt());
        }
        for i in 0..4 {
            values.push((sq[i] / n).sqrt());
        }
        values.extend_from_slice(&peaks);
        for i in 0..4 {
            values.push(sq[i]);
        }
        for i in 0..4 {
            values.push(vars[i] / n);
        }

        FeatureSnapshot {
            timestamp_s,
            values,
        }
    }
}

pub fn train_baseline(features: &[FeatureSnapshot], name: &str) -> Option<BaselineModel> {
    if features.is_empty() {
        return None;
    }

    let width = FEATURE_NAMES.len();
    let n = features.len() as f64;
    
    // Pass 1: Feature Statistics (Mean)
    let mut f_mean = vec![0.0; width];
    for snapshot in features {
        for (i, value) in snapshot.values.iter().enumerate() {
            f_mean[i] += value;
        }
    }
    for val in &mut f_mean { *val /= n; }

    // Pass 2: Feature Statistics (Std)
    let mut f_var = vec![0.0; width];
    for snapshot in features {
        for (i, value) in snapshot.values.iter().enumerate() {
            let d = value - f_mean[i];
            f_var[i] += d * d;
        }
    }
    let f_std: Vec<f64> = f_var
        .into_iter()
        .map(|v| (v / n).sqrt().max(0.000_001))
        .collect();

    // Pass 3: Distance Statistics (to compute dynamic threshold)
    let mut distances = Vec::with_capacity(features.len());
    for snapshot in features {
        let mut dist = 0.0;
        for i in 0..width {
            dist += (snapshot.values[i] - f_mean[i]).abs() / f_std[i];
        }
        distances.push(dist / width as f64);
    }

    let mean_dist: f64 = distances.iter().sum::<f64>() / n;
    let var_dist: f64 = distances.iter().map(|d| (d - mean_dist).powi(2)).sum::<f64>() / n;
    let std_dist = var_dist.sqrt().max(0.000_001);

    // Variance Check: Detect if the training data is too static
    // We check if the sum of standard deviations across major axes is below a noise floor.
    let total_variance: f64 = f_std.iter().take(4).sum();
    if total_variance < 0.005 {
        // We still return a model, but the UI should ideally warn about this.
        // For now, we'll prefix the name to flag it or let the user decide.
    }

    Some(BaselineModel {
        name: name.to_string(),
        feature_mean: f_mean,
        feature_std: f_std,
        mean_distance: mean_dist,
        std_distance: std_dist,
        sensitivity: 2.0, // Default: 2 Stds
        samples: features.len(),
    })
}

pub fn parse_score_line(line: &str) -> Option<(f64, String)> {
    let parts: Vec<&str> = line.trim().split(',').map(str::trim).collect();
    if parts.len() != 2 {
        return None;
    }
    let score = parts[0].parse::<f64>().ok()?;
    if !score.is_finite() {
        return None;
    }
    Some((score.clamp(0.0, 100.0), parts[1].to_string()))
}

pub fn bytes_to_c_array(name: &str, bytes: &[u8]) -> String {
    let ident = sanitize_ident(name);
    let mut out = String::new();
    out.push_str("#include <cstdint>\n\n");
    out.push_str(&format!("const unsigned char {}_tflite[] = {{\n", ident));
    for chunk in bytes.chunks(12) {
        out.push_str("  ");
        for byte in chunk {
            out.push_str(&format!("0x{:02X}, ", byte));
        }
        out.push('\n');
    }
    out.push_str("};\n");
    out.push_str(&format!(
        "const unsigned int {}_tflite_len = {};\n",
        ident,
        bytes.len()
    ));
    out
}

pub fn deployment_sketch(model: Option<&BaselineModel>, imported: Option<&ImportedModel>) -> String {
    let mean_dist = model.map(|m| m.mean_distance).unwrap_or(0.0);
    let std_dist = model.map(|m| m.std_distance).unwrap_or(0.1);
    let sensitivity = model.map(|m| m.sensitivity).unwrap_or(2.0);
    
    let means = model
        .map(|m| c_float_array(&m.feature_mean))
        .unwrap_or_else(|| c_float_array(&vec![0.0; FEATURE_NAMES.len()]));
    let stds = model
        .map(|m| c_float_array(&m.feature_std))
        .unwrap_or_else(|| c_float_array(&vec![1.0; FEATURE_NAMES.len()]));
    
    let model_blob = imported
        .map(|m| m.c_array())
        .unwrap_or_else(|| "// No imported TFLite model embedded.\n".to_string());

    format!(
        r#"// NanoForge Edge AI deployment sketch.
// Stream sensor values as ax,ay,az,mag and inference as score,status.

{model_blob}

const int FEATURE_COUNT = 24;
const float BASELINE_MEAN[FEATURE_COUNT] = {means};
const float BASELINE_STD[FEATURE_COUNT] = {stds};

// Anomaly distance statistics
const float MEAN_DISTANCE = {mean_dist:.6}f;
const float STD_DISTANCE = {std_dist:.6}f;
const float SENSITIVITY = {sensitivity:.2}f;

float window_buf[128][4];
int window_index = 0;
int window_count = 0;

void setup() {{
  Serial.begin(115200);
  while (!Serial);
}}

void readSensors(float out[4]) {{
  // Replace this block with IMU/magnetometer reads for your board.
  // Nano 33 BLE Example:
  // if (IMU.accelerationAvailable()) {{
  //   IMU.readAcceleration(out[0], out[1], out[2]);
  //   out[3] = sqrt(out[0]*out[0] + out[1]*out[1] + out[2]*out[2]);
  // }}
  float t = millis() / 1000.0f;
  out[0] = sin(t);
  out[1] = cos(t * 0.7f);
  out[2] = sin(t * 0.33f) * 0.5f;
  out[3] = sqrt(out[0] * out[0] + out[1] * out[1] + out[2] * out[2]);
}}

void pushWindow(float sample[4]) {{
  for (int i = 0; i < 4; i++) window_buf[window_index][i] = sample[i];
  window_index = (window_index + 1) % 128;
  if (window_count < 128) window_count++;
}}

bool computeFeatures(float features[FEATURE_COUNT]) {{
  if (window_count < 128) return false;
  float mean[4] = {{0, 0, 0, 0}};
  float sq[4] = {{0, 0, 0, 0}};
  float peak[4] = {{0, 0, 0, 0}};
  for (int row = 0; row < 128; row++) {{
    for (int ch = 0; ch < 4; ch++) {{
      float v = window_buf[row][ch];
      mean[ch] += v;
      sq[ch] += v * v;
      if (abs(v) > peak[ch]) peak[ch] = abs(v);
    }}
  }}
  for (int ch = 0; ch < 4; ch++) mean[ch] /= 128.0f;

  float var[4] = {{0, 0, 0, 0}};
  for (int row = 0; row < 128; row++) {{
    for (int ch = 0; ch < 4; ch++) {{
      float d = window_buf[row][ch] - mean[ch];
      var[ch] += d * d;
    }}
  }}

  int k = 0;
  for (int ch = 0; ch < 4; ch++) features[k++] = mean[ch];
  for (int ch = 0; ch < 4; ch++) features[k++] = sqrt(var[ch] / 128.0f);
  for (int ch = 0; ch < 4; ch++) features[k++] = sqrt(sq[ch] / 128.0f);
  for (int ch = 0; ch < 4; ch++) features[k++] = peak[ch];
  for (int ch = 0; ch < 4; ch++) features[k++] = sq[ch];
  for (int ch = 0; ch < 4; ch++) features[k++] = var[ch] / 128.0f;
  return true;
}}

float anomalyScore(float features[FEATURE_COUNT]) {{
  float dist = 0.0f;
  for (int i = 0; i < FEATURE_COUNT; i++) {{
    float scale = max(BASELINE_STD[i], 0.000001f);
    dist += abs(features[i] - BASELINE_MEAN[i]) / scale;
  }}
  float normalized_dist = dist / FEATURE_COUNT;
  
  float z_score = (normalized_dist - MEAN_DISTANCE) / max(STD_DISTANCE, 0.000001f);
  float score = (z_score / max(SENSITIVITY, 0.1f)) * 100.0f;
  return constrain(score, 0.0f, 100.0f);
}}

void loop() {{
  float sample[4];
  readSensors(sample);
  pushWindow(sample);

  // Raw values
  Serial.print(sample[0], 6); Serial.print(",");
  Serial.print(sample[1], 6); Serial.print(",");
  Serial.print(sample[2], 6); Serial.print(",");
  Serial.println(sample[3], 6);

  float features[FEATURE_COUNT];
  if (computeFeatures(features)) {{
    float score = anomalyScore(features);
    Serial.print(score, 2);
    Serial.print(",");
    Serial.println(score >= 70.0f ? "Anomaly" : "Normal");
  }}

  delay(25);
}}
"#
    )
}

fn c_float_array(values: &[f64]) -> String {
    let body = values
        .iter()
        .map(|v| format!("{:.6}f", v))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{{ {} }}", body)
}

fn join_f64(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:.8}", v))
        .collect::<Vec<_>>()
        .join(", ")
}

fn escape_json(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

fn sanitize_ident(value: &str) -> String {
    let mut ident = String::new();
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            ident.push(ch.to_ascii_lowercase());
        } else {
            ident.push('_');
        }
    }
    if ident.is_empty() || ident.as_bytes()[0].is_ascii_digit() {
        ident.insert(0, '_');
    }
    ident
}

fn read_json_string(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let start = text.find(&needle)?;
    let after_key = &text[start + needle.len()..];
    let colon = after_key.find(':')?;
    let after_colon = after_key[colon + 1..].trim_start();
    let value = after_colon.strip_prefix('"')?;
    let end = value.find('"')?;
    Some(value[..end].to_string())
}

fn read_json_number(text: &str, key: &str) -> Option<f64> {
    let needle = format!("\"{}\"", key);
    let start = text.find(&needle)?;
    let after_key = &text[start + needle.len()..];
    let colon = after_key.find(':')?;
    let after_colon = after_key[colon + 1..].trim_start();
    let end = after_colon
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+')))
        .unwrap_or(after_colon.len());
    after_colon[..end].parse::<f64>().ok()
}

fn read_json_array(text: &str, key: &str) -> Vec<f64> {
    let needle = format!("\"{}\"", key);
    let Some(start) = text.find(&needle) else {
        return Vec::new();
    };
    let after_key = &text[start + needle.len()..];
    let Some(open) = after_key.find('[') else {
        return Vec::new();
    };
    let after_open = &after_key[open + 1..];
    let Some(close) = after_open.find(']') else {
        return Vec::new();
    };
    after_open[..close]
        .split(',')
        .filter_map(|part| part.trim().parse::<f64>().ok())
        .collect()
}
