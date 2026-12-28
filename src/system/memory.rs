use sysinfo::System;

#[derive(Debug, Default)]
pub struct MemInfo {
    pub total_memory: u64,
    pub available_memory: u64,
    pub total_swap_memory: u64,
    pub free_swap_memory: u64,
}

impl MemInfo {
    pub fn update(&mut self, system: &System) {
        self.total_memory = system.total_memory();
        self.available_memory = system.available_memory();
        self.total_swap_memory = system.total_swap();
        self.free_swap_memory = system.free_swap();
    }

    pub fn used_memory(&self) -> u64 {
        self.total_memory - self.available_memory
    }

    pub fn used_swap(&self) -> u64 {
        self.total_swap_memory - self.free_swap_memory
    }
}
