use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
};

use crate::display::red_zone::RedZone;
use crate::display::{
    bar,
    gauge::{self, GaugeConfig},
};
use crate::sensors::{SensorCategory, SystemMetrics};

struct GaugeItem {
    title: &'static str,
    value: f64,
    min: f64,
    max: f64,
    divisions: usize,
    red_zone: Option<RedZone>,
}

pub fn render(frame: &mut Frame, metrics: &SystemMetrics) {
    let area = frame.area();

    let outer = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let inner = outer.inner(area);
    frame.render_widget(outer, area);
    let area = inner;

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(area);

    // Header
    let header = Paragraph::new("SYS-TEMP // HARDWARE TEMPERATURE")
        .style(Style::default().fg(Color::Red))
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(header, layout[0]);

    // Main area: gauges + bars
    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(17),
            Constraint::Length(1),
            Constraint::Min(6),
        ])
        .split(layout[1]);

    frame.render_widget(
        Block::default()
            .borders(Borders::TOP)
            .border_style(Style::default().fg(Color::DarkGray)),
        sections[1],
    );

    // Gauge definitions
    let mut gauge_items = Vec::new();

    if let Some(cpu) = metrics
        .temperatures
        .iter()
        .find(|s| s.category == SensorCategory::Cpu && s.name.starts_with("Package"))
    {
        gauge_items.push(GaugeItem {
            title: "CPU TEMP",
            value: cpu.temperature as f64,
            min: 0.0,
            max: 120.0,
            divisions: 6,
            red_zone: Some(RedZone::new(80.0)),
        });
    }

    if let Some(gpu) = metrics
        .temperatures
        .iter()
        .find(|s| s.category == SensorCategory::Gpu)
    {
        gauge_items.push(GaugeItem {
            title: "GPU TEMP",
            value: gpu.temperature as f64,
            min: 0.0,
            max: 100.0,
            divisions: 5,
            red_zone: Some(RedZone::new(60.0)),
        });
    }

    if let Some(ssd) = metrics
        .temperatures
        .iter()
        .find(|s| s.category == SensorCategory::Ssd && s.name == "Composite")
    {
        gauge_items.push(GaugeItem {
            title: "SSD TEMP",
            value: ssd.temperature as f64,
            min: 0.0,
            max: 100.0,
            divisions: 5,
            red_zone: Some(RedZone::new(60.0)),
        });
    }

    // Render analog gauges
    if !gauge_items.is_empty() {
        let available = sections[0];
        let count = gauge_items.len();

        let columns = count.min(3).min(((available.width as usize) / 24).max(1));
        let rows = count.div_ceil(columns);

        let max_cell_width = available.width / columns as u16;
        let max_cell_height = available.height / rows as u16;

        let gauge_height = max_cell_height.min(max_cell_width / 2);
        let gauge_width = gauge_height.saturating_mul(2);

        if gauge_width >= 15 && gauge_height >= 9 {
            let total_width = gauge_width * columns as u16;
            let total_height = gauge_height * rows as u16;

            let start_x = available.x + available.width.saturating_sub(total_width) / 2;
            let start_y = available.y + available.height.saturating_sub(total_height) / 2;

            for (i, item) in gauge_items.iter().enumerate() {
                let col = i % columns;
                let row = i / columns;

                let cell = Rect {
                    x: start_x + col as u16 * gauge_width,
                    y: start_y + row as u16 * gauge_height,
                    width: gauge_width,
                    height: gauge_height,
                };

                gauge::render(
                    frame,
                    cell,
                    &GaugeConfig {
                        title: item.title,
                        value: item.value,
                        min: item.min,
                        max: item.max,
                        divisions: item.divisions,
                        red_zone: item.red_zone,
                    },
                );
            }
        }
    } else {
        frame.render_widget(
            Paragraph::new("No temperature sensors found")
                .style(Style::default().fg(Color::Yellow)),
            sections[0],
        );
    }

    // Horizontal bars
    let gpu = metrics.gpus.first();

    let cpu_value = metrics
        .cpu
        .average_clock_mhz
        .map(|v| format!("{:.0} MHz", v))
        .unwrap_or_else(|| "N/A".into());

    let cpu_percent = metrics.cpu.average_clock_percent;

    let memory_value = format!(
        "{:.1} / {:.1} GiB",
        metrics.memory.used_bytes as f64 / 1_073_741_824.0,
        metrics.memory.total_bytes as f64 / 1_073_741_824.0,
    );

    let memory_percent = Some(metrics.memory.usage_percent);

    let gpu_graphics_value = gpu
        .and_then(|g| {
            Some(format!(
                "{} / {} MHz",
                g.graphics_clock_mhz?, g.graphics_max_clock_mhz?
            ))
        })
        .unwrap_or_else(|| "N/A".into());

    let gpu_graphics_percent = gpu.and_then(|g| {
        let current = g.graphics_clock_mhz?;
        let max = g.graphics_max_clock_mhz?;
        (max > 0).then_some(current as f64 / max as f64 * 100.0)
    });

    let gpu_memory_value = gpu
        .and_then(|g| {
            Some(format!(
                "{} / {} MHz",
                g.memory_clock_mhz?, g.memory_max_clock_mhz?
            ))
        })
        .unwrap_or_else(|| "N/A".into());

    let gpu_memory_percent = gpu.and_then(|g| {
        let current = g.memory_clock_mhz?;
        let max = g.memory_max_clock_mhz?;
        (max > 0).then_some(current as f64 / max as f64 * 100.0)
    });

    let gpu_video_value = gpu
        .and_then(|g| g.video_clock_mhz)
        .map(|v| format!("{} MHz (ratio N/A)", v))
        .unwrap_or_else(|| "N/A".into());

    let gpu_sm_value = gpu
        .and_then(|g| Some(format!("{} / {} MHz", g.sm_clock_mhz?, g.sm_max_clock_mhz?)))
        .unwrap_or_else(|| "N/A".into());

    let gpu_sm_percent = gpu.and_then(|g| {
        let current = g.sm_clock_mhz?;
        let max = g.sm_max_clock_mhz?;
        (max > 0).then_some(current as f64 / max as f64 * 100.0)
    });

    let bars = [
        ("MEMORY", memory_percent, memory_value),
        ("CPU CLOCK AVG", cpu_percent, cpu_value),
        ("GPU GRAPHICS", gpu_graphics_percent, gpu_graphics_value),
        ("GPU MEMORY", gpu_memory_percent, gpu_memory_value),
        ("GPU VIDEO", None, gpu_video_value),
        ("GPU SM", gpu_sm_percent, gpu_sm_value),
    ];

    let bar_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1); 6])
        .split(sections[2]);

    for (i, (title, percent, value)) in bars.iter().enumerate() {
        bar::render(frame, bar_layout[i], title, *percent, value);
    }

    // Footer
    let footer = Paragraph::new("Q / ESC : EXIT").style(Style::default().fg(Color::Gray));

    frame.render_widget(footer, layout[2]);
}
