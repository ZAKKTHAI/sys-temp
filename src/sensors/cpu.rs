use std::fs;

use super::CpuMetrics;

pub fn collect() -> CpuMetrics {
    let root = "/sys/devices/system/cpu";

    let Ok(entries) = fs::read_dir(root) else {
        return CpuMetrics::default();
    };

    let mut total_mhz = 0.0;
    let mut total_percent = 0.0;

    let mut clock_count = 0;
    let mut percent_count = 0;

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();

        if !name.starts_with("cpu") || !name[3..].chars().all(|c| c.is_ascii_digit()) {
            continue;
        }

        let cpu_path = entry.path().join("cpufreq");

        // 現在のクロック
        let current_path = cpu_path.join("scaling_cur_freq");

        let Ok(current) = fs::read_to_string(current_path) else {
            continue;
        };

        let Ok(current_khz) = current.trim().parse::<f64>() else {
            continue;
        };

        let current_mhz = current_khz / 1000.0;

        total_mhz += current_mhz;
        clock_count += 1;

        // 最大クロックに対する割合
        let max_path = cpu_path.join("scaling_max_freq");

        let Ok(max) = fs::read_to_string(max_path) else {
            continue;
        };

        let Ok(max_khz) = max.trim().parse::<f64>() else {
            continue;
        };

        if max_khz <= 0.0 {
            continue;
        }

        total_percent += (current_khz / max_khz) * 100.0;
        percent_count += 1;
    }

    CpuMetrics {
        average_clock_mhz: (clock_count > 0).then_some(total_mhz / clock_count as f64),

        average_clock_percent: (percent_count > 0).then_some(total_percent / percent_count as f64),

        core_count: clock_count,
    }
}
