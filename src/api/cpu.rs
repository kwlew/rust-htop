use crate::system::parser::{self, parse_cpu_line};

pub struct CpuInfo {
    data: String,
    cores: u16,
    threads: u16,
    previous: Option<CpuSample>,
}

#[derive(Debug)]
pub struct CpuSample {
    total: u64,
    idle: u64,
}

impl CpuInfo {
    pub fn new() -> Self {
        let data = parser::read("/proc/cpuinfo");

        let cores = parser::parse_key_int(String::from("cpu cores"), &data) as u16;

        let threads = data
            .lines()
            .filter(|line| line.starts_with("processor"))
            .count() as u16;

        Self {
            data,
            cores,
            threads,
            previous: None,
        }
    }

    pub fn update(&mut self) {
        let stat = parser::read("/proc/stat");

        let Some(line) = stat.lines().next() else {
            return;
        };

        let Some(values) = parser::parse_cpu_line(line) else {
            return;
        };

        let Some(current) = CpuSample::new(&values) else {
            return;
        };

        if let Some(previous) = &self.previous {
            if let Some(usage) = current.usage(previous) {
                println!("CPU: {:.2}%", usage);
            }
        }

        self.previous = Some(current);
    }
}

impl CpuSample {
    pub fn new(values: &[u64]) -> Option<Self> {
        if values.len() < 8 {
            return None;
        }

        let total = values[..8].iter().sum();
        let idle = values[3] + values[4];

        Some(Self { total, idle })
    }

    pub fn usage(&self, previous: &Self) -> Option<f64> {
        let total = self.total.checked_sub(previous.total)?;
        let idle = self.idle.checked_sub(previous.idle)?;

        if total == 0 {
            return None;
        }

        let busy = total.checked_sub(idle)?;

        Some(busy as f64 / total as f64 * 100.0)
    }
}
