// plotter.rs — Real-time rolling-buffer plotter using egui_plot.
// Maintains per-channel VecDeque buffers, supports toggling and Y-scale.

use eframe::egui;
use egui_plot::{Legend, Line, Plot, PlotPoints};
use std::collections::VecDeque;

pub const MAX_SAMPLES: usize = 1000;

// ── Channel ──────────────────────────────────────────────────────────────────

/// A single data channel with a rolling buffer.
pub struct Channel {
    pub name: String,
    pub values: VecDeque<f64>,
    pub visible: bool,
    pub color: egui::Color32,
}

impl Channel {
    pub fn new(name: &str, color: egui::Color32) -> Self {
        Self {
            name: name.to_string(),
            values: VecDeque::with_capacity(MAX_SAMPLES),
            visible: true,
            color,
        }
    }

    pub fn push(&mut self, value: f64) {
        if self.values.len() >= MAX_SAMPLES {
            self.values.pop_front();
        }
        self.values.push_back(value);
    }

    pub fn clear(&mut self) {
        self.values.clear();
    }
}

// ── PlotBuffer ───────────────────────────────────────────────────────────────

/// Collection of channels for multi-signal plotting.
pub struct PlotBuffer {
    pub channels: Vec<Channel>,
}

impl PlotBuffer {
    /// Create a new buffer from channel definitions.
    pub fn new(names: &[&str], colors: &[(u8, u8, u8)]) -> Self {
        let channels = names
            .iter()
            .zip(colors.iter().cycle())
            .map(|(n, (r, g, b))| Channel::new(n, egui::Color32::from_rgb(*r, *g, *b)))
            .collect();
        Self { channels }
    }

    /// Push a multi-channel reading.
    pub fn push_reading(&mut self, values: &[f64]) {
        for (ch, val) in self.channels.iter_mut().zip(values.iter()) {
            ch.push(*val);
        }
    }

    /// Clear all channel data.
    pub fn clear(&mut self) {
        for ch in &mut self.channels {
            ch.clear();
        }
    }

    /// Render the plot into the given `Ui`.
    #[allow(dead_code)]
    pub fn render(&self, ui: &mut egui::Ui) {
        self.render_with_id(ui, "sensor_plot");
    }

    pub fn render_with_id(&self, ui: &mut egui::Ui, id: &str) {
        let (min_y, max_y) = self.y_range();

        Plot::new(id)
            .legend(Legend::default())
            .height(ui.available_height())
            .include_y(min_y)
            .include_y(max_y)
            .allow_boxed_zoom(true)
            .allow_drag(true)
            .allow_scroll(true)
            .show(ui, |plot_ui| {
                for ch in &self.channels {
                    if !ch.visible || ch.values.is_empty() {
                        continue;
                    }
                    let points: Vec<[f64; 2]> = ch
                        .values
                        .iter()
                        .enumerate()
                        .map(|(i, v)| [i as f64, *v])
                        .collect();
                    let line = Line::new(PlotPoints::new(points))
                        .name(&ch.name)
                        .color(ch.color)
                        .width(1.5);
                    plot_ui.line(line);
                }
            });
    }

    fn y_range(&self) -> (f64, f64) {
        let mut min: f64 = -2.0;
        let mut max: f64 = 2.0;

        for value in self
            .channels
            .iter()
            .filter(|ch| ch.visible)
            .flat_map(|ch| ch.values.iter())
            .copied()
            .filter(|v| v.is_finite())
        {
            min = min.min(value);
            max = max.max(value);
        }

        if (max - min).abs() < f64::EPSILON {
            (min - 1.0, max + 1.0)
        } else {
            let pad = ((max - min) * 0.1).max(0.25);
            (min - pad, max + pad)
        }
    }
}
