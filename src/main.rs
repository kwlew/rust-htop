mod frontend;
mod system;
mod utils;

use std::thread;
use std::time::Duration;
use system::SystemMonitor;

fn main() -> Result<(), sysinfo::Error> {
    let mut monitor = SystemMonitor::new()?;

    loop {
        thread::sleep(Duration::from_millis(500));

        monitor.update();

        if let Some(usage) = monitor.cpu.usage {
            println!("CPU: {:.2}%", usage);
        }

        println!(
            "RAM: {:.2} / {:.2} GiB",
            utils::units::to_gigabites(monitor.memory.used_memory()),
            utils::units::to_gigabites(monitor.memory.total_memory),
        );

        println!(
            "Swap: {:.2} / {:.2} GiB",
            utils::units::to_gigabites(monitor.memory.used_swap()),
            utils::units::to_gigabites(monitor.memory.total_swap_memory),
        );

        println!("Physical cores: {:?}", monitor.cpu.cores);
        println!("Logical CPUs: {}", monitor.cpu.threads);
        println!("Per-thread: {:?}", monitor.cpu.thread_usage);
    }
}
