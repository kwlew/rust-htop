use crate::system::parser::{self, read};

/// Memory struct for memory module
pub struct MemInfo {
    data: String,
    total_memory: u64,
    available_memory: u64,
    total_swap_memory: u64,
    free_swap_memory: u64,
}

impl MemInfo {
    pub fn new() -> Self {
        let mut memory = Self {
            data: read("/proc/meminfo"),
            total_memory: 0,
            available_memory: 0,
            total_swap_memory: 0,
            free_swap_memory: 0,
        };
        memory.update();
        memory
    }

    pub fn update(&mut self) {
        self.data = parser::read("/proc/meminfo");
        self.total_memory = self.update_value("MemInfo");
        self.available_memory = self.update_value("MemAvailable");
        self.total_swap_memory = self.update_value("SwapTotal");
        self.free_swap_memory = self.update_value("SwapFree");
    }

    fn update_value(&self, key: &str) -> u64 {
        parser::parse_key_int(String::from(key), &self.data)
    }
}
