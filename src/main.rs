use std::{thread, time::Duration};

mod api;
mod system;

fn main() {
    let mut memory = api::memory::MemInfo::new();
    let mut cpu = api::cpu::CpuInfo::new();

    loop {
        cpu.update();
        memory.update();
        thread::sleep(Duration::from_millis(1000));
    }
}
