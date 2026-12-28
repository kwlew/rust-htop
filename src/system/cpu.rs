use sysinfo::{Components, System};

pub struct CpuInfo {
    pub cores: Option<usize>,
    pub threads: usize,
    pub usage: Option<f32>,
    pub thread_usage: Vec<f32>,
    pub temperature: Option<f32>,
    pub core_temperatures: Vec<(u32, f32)>,
}

impl CpuInfo {
    pub fn new(system: &System) -> Self {
        let cores = System::physical_core_count().ok();
        let threads = system.cpus().len();

        Self {
            cores,
            threads,
            usage: None,
            thread_usage: Vec::with_capacity(threads),
            temperature: None,
            core_temperatures: Vec::with_capacity(cores.unwrap_or(0)),
        }
    }

    pub fn update(&mut self, system: &System, components: &Components) {
        self.usage = Some(system.global_cpu_usage());

        self.thread_usage.clear();

        for cpu in system.cpus() {
            self.thread_usage.push(cpu.usage());
        }

        self.update_temperatures(components);
    }

    fn update_temperatures(&mut self, components: &Components) {
        self.temperature = None;
        self.core_temperatures.clear();

        for component in components {
            let label = component.label().to_lowercase();

            let Some(temp) = component.temperature() else {
                continue;
            };

            if label == "coretemp package id 0" {
                self.temperature = Some(temp);
                continue;
            }

            if let Some(id) = label.strip_prefix("coretemp core ") {
                if let Ok(id) = id.parse::<u32>() {
                    self.core_temperatures.push((id, temp));
                }
            }
        }

        self.core_temperatures.sort_unstable_by_key(|&(id, _)| id);
    }
}
