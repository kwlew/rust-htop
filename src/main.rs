mod frontend;
mod system;
mod utils;

use std::thread;
use std::time::Duration;
use system::SystemMonitor;

fn main() -> Result<(), sysinfo::Error> {
    let mut monitor = SystemMonitor::new()?;

    let debug = true;
    if debug {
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

            const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

            for disk in &monitor.storage.disks {
                println!("Name: {:?}", disk.name);
                println!("Type: {:?}", disk.kind);
                println!("Mount: {:?}", disk.mount_point);
                println!("Filesystem: {:?}", disk.filesystem);

                println!("Total: {:.2} GiB", disk.total_space as f64 / GIB);
                println!("Used: {:.2} GiB", disk.used_space() as f64 / GIB);
                println!("Available: {:.2} GiB", disk.available_space as f64 / GIB);

                if let Some(usage) = disk.usage_percentage() {
                    println!("Usage: {:.2}%", usage);
                }

                if let Some(io) = disk.io {
                    println!("Read: {} bytes", io.read_bytes);
                    println!("Written: {} bytes", io.written_bytes);
                }

                println!();
            }
        }
    } else {
        return Ok(());
    }
}
