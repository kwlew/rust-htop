pub mod cpu;
pub mod fan;
pub mod memory;

use sysinfo::System;

use cpu::CpuInfo;
use memory::MemInfo;

pub struct SystemMonitor {
    system: System,
    pub cpu: CpuInfo,
    pub memory: MemInfo,
}

impl SystemMonitor {
    pub fn new() -> Result<Self, sysinfo::Error> {
        let mut system = System::new()?;

        system.refresh_cpu_usage();
        system.refresh_memory();

        let cpu = CpuInfo::new(&system);
        let mut memory = MemInfo::default();
        memory.update(&system);

        Ok(Self {
            system,
            cpu: cpu,
            memory: memory,
        })
    }

    pub fn update(&mut self) {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();

        self.cpu.update(&self.system);
        self.memory.update(&self.system);
    }
}
