pub mod cpu;
pub mod disk;
pub mod fan;
pub mod gpu;
pub mod memory;
pub mod network;

use sysinfo::{Components, System};

use cpu::CpuInfo;
use disk::StorageInfo;
use fan::FanInfo;
use gpu::GpuInfo;
use memory::MemInfo;
use network::NetworkInfo;

pub struct SystemMonitor {
    system: System,
    components: Components,

    pub cpu: CpuInfo,
    pub fan: Option<FanInfo>,
    pub gpu: Option<GpuInfo>,
    pub memory: MemInfo,
    pub network: NetworkInfo,
    pub storage: StorageInfo,
}

impl SystemMonitor {
    pub fn new() -> Result<Self, sysinfo::Error> {
        let mut system = System::new()?;
        let components = Components::new_with_refreshed_list()?;

        system.refresh_cpu_usage();
        system.refresh_memory();

        let cpu = CpuInfo::new(&system);

        let fan = FanInfo::new().ok();

        let gpu = GpuInfo::new(0).ok();

        let mut memory = MemInfo::default();
        memory.update(&system);

        let network = NetworkInfo::new()?;

        let storage = StorageInfo::new()?;

        Ok(Self {
            system,
            components,
            cpu,
            fan,
            gpu,
            memory,
            network,
            storage,
        })
    }

    pub fn update(&mut self) {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.components.refresh(true);

        self.cpu.update(&self.system, &self.components);
        self.memory.update(&self.system);

        self.network.update();
        self.storage.update();

        if let Some(fan) = &mut self.fan {
            fan.update();
        }

        if let Some(gpu) = &mut self.gpu {
            if let Err(error) = gpu.update() {
                eprintln!("Failed to update GPU info: {:?}", error);
            }
        }
    }
}
