use std::{thread, time::Duration};

mod system;
mod utils;

fn main() {
    let mut memory = system::memory::MemInfo::new();
    let mut cpu = system::cpu::CpuInfo::new();

    loop {
        cpu.update();
        memory.update();
        thread::sleep(Duration::from_millis(1000));
    }
}
