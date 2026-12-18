use std::fs;
use std::path::Path;

use super::{Sensor, SensorCategory};

pub fn collect() -> Vec<Sensor> {
    let mut sensors = Vec::new();
    let root = Path::new("/sys/class/hwmon");

    let Ok(devices) = fs::read_dir(root) else {
        return sensors;
    };

    for device in devices.flatten() {
        let path = device.path();

        let chip = fs::read_to_string(path.join("name"))
            .unwrap_or_else(|_| "unknown".into())
            .trim()
            .to_string();

        let category = match chip.as_str() {
            "coretemp" => SensorCategory::Cpu,
            "nvme" => SensorCategory::Ssd,
            _ => SensorCategory::Other,
        };

        let Ok(entries) = fs::read_dir(&path) else {
            continue;
        };

        for entry in entries.flatten() {
            let file = entry.path();
            let filename = file.file_name().and_then(|n| n.to_str()).unwrap_or("");

            if !filename.starts_with("temp") || !filename.ends_with("_input") {
                continue;
            }

            let Ok(value) = fs::read_to_string(&file) else {
                continue;
            };

            let Ok(millidegrees) = value.trim().parse::<f32>() else {
                continue;
            };

            let label_file = file.with_file_name(filename.replace("_input", "_label"));

            let name = fs::read_to_string(label_file)
                .unwrap_or_else(|_| filename.replace("_input", ""))
                .trim()
                .to_string();

            sensors.push(Sensor {
                device: chip.clone(),
                name,
                temperature: millidegrees / 1000.0,
                category: category.clone(),
            });
        }
    }

    sensors
}
