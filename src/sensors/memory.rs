use std::fs;

use super::MemoryMetrics;

pub fn collect() -> MemoryMetrics {
    let Ok(contents) = fs::read_to_string("/proc/meminfo") else {
        return MemoryMetrics::default();
    };

    let mut total = 0;
    let mut available = 0;

    for line in contents.lines() {
        let mut fields = line.split_whitespace();

        match fields.next() {
            Some("MemTotal:") => {
                total = fields
                    .next()
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(0)
                    * 1024;
            }
            Some("MemAvailable:") => {
                available = fields
                    .next()
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(0)
                    * 1024;
            }
            _ => {}
        }
    }

    let used = total.saturating_sub(available);

    MemoryMetrics {
        total_bytes: total,
        used_bytes: used,
        usage_percent: if total > 0 {
            used as f64 / total as f64 * 100.0
        } else {
            0.0
        },
    }
}
