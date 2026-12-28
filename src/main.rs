mod frontend;
mod system;
mod utils;

use std::thread;
use std::time::Duration;
use system::SystemMonitor;
use utils::units::{to_gigabits, to_megabits};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let mut monitor = SystemMonitor::new()?;

    let debug = false;
    if debug {
        loop {
            thread::sleep(Duration::from_millis(500));

            monitor.update();

            println!("=== CPU ===");
            if let Some(usage) = monitor.cpu.usage {
                println!("Usage: {:.2}%", usage);
            }
            if let Some(temp) = monitor.cpu.temperature {
                println!("Temperature: {:.1}°C", temp);
            }
            if let Some(cores) = monitor.cpu.cores {
                println!("Physical cores: {}", cores);
            }
            println!("Logical CPUs: {}", monitor.cpu.threads);
            for (index, usage) in monitor.cpu.thread_usage.iter().enumerate() {
                println!("  Thread {:>2}: {:>6.2}%", index, usage);
            }
            for (id, temp) in &monitor.cpu.core_temperatures {
                println!("  Core {:>2}: {:.1}°C", id, temp);
            }

            println!();
            println!("=== Memory ===");
            println!(
                "RAM: {:.2} / {:.2} GiB",
                to_gigabits(monitor.memory.used_memory()),
                to_gigabits(monitor.memory.total_memory),
            );
            println!(
                "Swap: {:.2} / {:.2} GiB",
                to_gigabits(monitor.memory.used_swap()),
                to_gigabits(monitor.memory.total_swap_memory),
            );

            if let Some(gpu) = &monitor.gpu {
                println!();
                println!("=== GPU ===");
                println!("Name: {}", gpu.name());
                if let Some(usage) = gpu.usage() {
                    println!("Usage: {}%", usage);
                }
                if let Some(temp) = gpu.temperature() {
                    println!("Temperature: {}°C", temp);
                }
                if let Some(power) = gpu.power_usage() {
                    println!("Power: {:.2} W", power);
                }
            }

            if let Some(fan) = &monitor.fan {
                println!();
                println!("=== Fans ===");
                if fan.fans().is_empty() {
                    println!("No fans detected");
                }
                for fan in fan.fans() {
                    match fan.rpm {
                        Some(rpm) => println!("{}: {} RPM", fan.label, rpm),
                        None => println!("{}: N/A", fan.label),
                    }
                }
            }

            println!();
            println!("=== Disks ===");
            for disk in &monitor.storage.disks {
                println!(
                    "{} on {} ({}, {})",
                    disk.name.display(),
                    disk.mount_point.display(),
                    disk.kind,
                    disk.filesystem.display(),
                );
                println!(
                    "  Used: {:.2} / {:.2} GiB",
                    to_gigabits(disk.used_space()),
                    to_gigabits(disk.total_space),
                );
                println!("  Available: {:.2} GiB", to_gigabits(disk.available_space));
                if let Some(usage) = disk.usage_percentage() {
                    println!("  Usage: {:.2}%", usage);
                }
                if let Some(io) = disk.io {
                    println!("  Read: {:.2} MiB", to_megabits(io.read_bytes));
                    println!("  Written: {:.2} MiB", to_megabits(io.written_bytes));
                }
            }

            println!();
            println!("=== Network ===");
            for interface in &monitor.network.interfaces {
                println!("{} ({})", interface.name.display(), interface.state);
                for address in &interface.addresses {
                    println!("  Address: {}", address);
                }
                println!(
                    "  Received: {:.2} MiB (total {:.2} GiB)",
                    to_megabits(interface.received),
                    to_gigabits(interface.total_received),
                );
                println!(
                    "  Transmitted: {:.2} MiB (total {:.2} GiB)",
                    to_megabits(interface.transmitted),
                    to_gigabits(interface.total_transmitted),
                );
            }

            println!();
        }
    } else {
        frontend::ui::UI::new(monitor).run()?;
        return Ok(());
    }
}
