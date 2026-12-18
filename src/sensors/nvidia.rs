use std::process::Command;

use super::{GpuMetrics, Sensor, SensorCategory};

// GPU温度
pub fn collect() -> Vec<Sensor> {
    let output = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,temperature.gpu",
            "--format=csv,noheader,nounits",
        ])
        .output();

    let Ok(output) = output else {
        return Vec::new();
    };

    if !output.status.success() {
        return Vec::new();
    }

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let mut fields = line.splitn(2, ',');

            let device = fields.next()?.trim().to_string();
            let temperature = fields.next()?.trim().parse::<f32>().ok()?;

            Some(Sensor {
                device,
                name: "GPU Core".into(),
                temperature,
                category: SensorCategory::Gpu,
            })
        })
        .collect()
}

// GPUクロック・使用率
pub fn collect_metrics() -> Vec<GpuMetrics> {
    let current = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,clocks.gr,clocks.mem,clocks.video,clocks.sm,utilization.gpu",
            "--format=csv,noheader,nounits",
        ])
        .output();

    let maximum = Command::new("nvidia-smi")
        .args([
            "--query-gpu=clocks.max.gr,clocks.max.mem,clocks.max.sm",
            "--format=csv,noheader,nounits",
        ])
        .output();

    let (Ok(current), Ok(maximum)) = (current, maximum) else {
        return Vec::new();
    };

    if !current.status.success() || !maximum.status.success() {
        return Vec::new();
    }

    let current_text = String::from_utf8_lossy(&current.stdout).into_owned();
    let current_lines: Vec<&str> = current_text.lines().collect();

    let maximum_text = String::from_utf8_lossy(&maximum.stdout).into_owned();
    let maximum_lines: Vec<&str> = maximum_text.lines().collect();

    current_lines
        .iter()
        .zip(maximum_lines.iter())
        .filter_map(|(current_line, maximum_line)| {
            let current_fields: Vec<&str> = current_line.split(',').map(str::trim).collect();

            let maximum_fields: Vec<&str> = maximum_line.split(',').map(str::trim).collect();

            if current_fields.len() < 6 || maximum_fields.len() < 3 {
                return None;
            }

            let parse = |value: &str| value.parse::<u32>().ok();

            Some(GpuMetrics {
                name: current_fields[0].to_string(),

                graphics_clock_mhz: parse(current_fields[1]),
                graphics_max_clock_mhz: parse(maximum_fields[0]),

                memory_clock_mhz: parse(current_fields[2]),
                memory_max_clock_mhz: parse(maximum_fields[1]),

                video_clock_mhz: parse(current_fields[3]),

                sm_clock_mhz: parse(current_fields[4]),
                sm_max_clock_mhz: parse(maximum_fields[2]),

                utilization_percent: parse(current_fields[5]),
            })
        })
        .collect()
}
