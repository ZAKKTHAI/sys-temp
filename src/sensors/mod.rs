pub mod cpu;
pub mod hwmon;
pub mod memory;
pub mod nvidia;

#[derive(Debug, Clone)]
pub struct Sensor {
    pub device: String,
    pub name: String,
    pub temperature: f32,
    pub category: SensorCategory,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SensorCategory {
    Cpu,
    Gpu,
    Ssd,
    Other,
}

#[derive(Debug, Clone, Default)]
pub struct CpuMetrics {
    pub average_clock_mhz: Option<f64>,
    pub average_clock_percent: Option<f64>,
    pub core_count: usize,
}

#[derive(Debug, Clone, Default)]
pub struct MemoryMetrics {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub usage_percent: f64,
}

#[derive(Debug, Clone, Default)]
pub struct GpuMetrics {
    pub name: String,

    pub graphics_clock_mhz: Option<u32>,
    pub graphics_max_clock_mhz: Option<u32>,

    pub memory_clock_mhz: Option<u32>,
    pub memory_max_clock_mhz: Option<u32>,

    pub video_clock_mhz: Option<u32>,

    pub sm_clock_mhz: Option<u32>,
    pub sm_max_clock_mhz: Option<u32>,

    pub utilization_percent: Option<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct SystemMetrics {
    pub temperatures: Vec<Sensor>,
    pub cpu: CpuMetrics,
    pub memory: MemoryMetrics,
    pub gpus: Vec<GpuMetrics>,
}
