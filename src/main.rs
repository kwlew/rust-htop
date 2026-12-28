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
            utils::units::to_gigabits(monitor.memory.used_memory()),
            utils::units::to_gigabits(monitor.memory.total_memory),
        );

        println!(
            "Swap: {:.2} / {:.2} GiB",
            utils::units::to_gigabits(monitor.memory.used_swap()),
            utils::units::to_gigabits(monitor.memory.total_swap_memory),
        );

        println!("Physical cores: {:?}", monitor.cpu.cores);
        println!("Logical CPUs: {}", monitor.cpu.threads);
        println!("Per-thread: {:?}", monitor.cpu.thread_usage);

        println!("CPU Temperature: {}°C", monitor.cpu.temperature.unwrap());

        if let Some(gpu) = &monitor.gpu {
            println!("GPU: {}", gpu.name());
            if let Some(usage) = gpu.usage() {
                println!("GPU Usage: {}%", usage);
            }
            if let Some(temp) = gpu.temperature() {
                println!("GPU Temperature: {}°C", temp);
            }
            if let Some(power) = gpu.power_usage() {
                println!("GPU Power Usage: {:.2} W", power);
            }
            if let Some(gpu) = &monitor.gpu {
                println!("GPU Temperature: {}°C", gpu.temperature().unwrap());
            }
        }
    }
}
