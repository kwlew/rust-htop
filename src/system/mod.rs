pub mod cpu;
pub mod disk;
pub mod fan;
pub mod gpu;
pub mod memory;

use sysinfo::{Components, System};

use cpu::CpuInfo;
use disk::DiskInfo;
use gpu::GpuInfo;
use memory::MemInfo;

use crate::system::disk::StorageInfo;

pub struct SystemMonitor {
    system: System,
    components: Components,

    pub cpu: CpuInfo,
    pub gpu: Option<GpuInfo>,
    pub memory: MemInfo,
    pub storage: StorageInfo,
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

        let storage = StorageInfo::new()?;

        Ok(Self {
            system,
            components,
            cpu,
            gpu,
            memory,
            storage,
        })
    }

    pub fn update(&mut self) {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.components.refresh(true);

        self.cpu.update(&self.system, &self.components);
        self.memory.update(&self.system);

        self.storage.update();

        if let Some(gpu) = &mut self.gpu {
            if let Err(error) = gpu.update() {
                eprintln!("Failed to update GPU info: {:?}", error);
            }
        }
    }
}
