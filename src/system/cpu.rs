use sysinfo::System;

pub struct CpuInfo {
    pub cores: Option<usize>,
    pub threads: usize,
    pub usage: Option<f32>,
    pub thread_usage: Vec<f32>,
}

impl CpuInfo {
    pub fn new(system: &System) -> Self {
        Self {
            cores: System::physical_core_count().ok(),
            threads: system.cpus().len(),
            usage: None,
            thread_usage: Vec::with_capacity(system.cpus().len()),
        }
    }

    pub fn update(&mut self, system: &System) {
        self.usage = Some(system.global_cpu_usage());

        self.thread_usage.clear();

        for cpu in system.cpus() {
            self.thread_usage.push(cpu.usage());
        }
    }
}
