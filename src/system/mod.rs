pub mod cpu;
pub mod fan;
pub mod gpu;
pub mod memory;

use sysinfo::{Components, System};

use cpu::CpuInfo;
use gpu::GpuInfo;
use memory::MemInfo;

pub struct SystemMonitor {
    system: System,
    components: Components,

    pub cpu: CpuInfo,
    pub gpu: Option<GpuInfo>,
    pub memory: MemInfo,
}

impl SystemMonitor {
    pub fn new() -> Result<Self, sysinfo::Error> {
        let mut system = System::new()?;
        let components = Components::new_with_refreshed_list()?;

        system.refresh_cpu_usage();
        system.refresh_memory();

        let cpu = CpuInfo::new(&system);

        let gpu = GpuInfo::new(0).ok();

        let mut memory = MemInfo::default();
        memory.update(&system);

        Ok(Self {
            system,
            components,
            cpu: cpu,
            gpu: gpu,
            memory: memory,
        })
    }

    pub fn update(&mut self) {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.components.refresh(true);

        self.cpu.update(&self.system, &self.components);
        self.memory.update(&self.system);

        if let Some(gpu) = &mut self.gpu {
            if let Err(error) = gpu.update() {
                eprintln!("Failed to update GPU info: {:?}", error);
            }
        }
    }
}
