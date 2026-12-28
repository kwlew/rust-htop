use std::{
    collections::HashSet,
    ffi::{OsStr, OsString},
    fs,
    path::{Path, PathBuf},
};

use sysinfo::{DiskKind, DiskUsage, Disks};

const SYS_BLOCK: &str = "/sys/class/block";

#[derive(Debug)]
pub struct DiskInfo {
    pub name: OsString,
    pub kind: DiskKind,
    pub mount_point: PathBuf,
    pub filesystem: OsString,
    pub total_space: u64,
    pub available_space: u64,
    /// Drive temperature in °C, if the kernel exposes a sensor for it.
    pub temperature: Option<f32>,

    pub io: Option<DiskUsage>,
}

impl DiskInfo {
    pub fn used_space(&self) -> u64 {
        self.total_space.saturating_sub(self.available_space)
    }

    pub fn usage_percentage(&self) -> Option<f64> {
        if self.total_space == 0 {
            None
        } else {
            Some(self.used_space() as f64 * 100.0 / self.total_space as f64)
        }
    }
}

pub struct StorageInfo {
    source: Disks,
    pub disks: Vec<DiskInfo>,
}

impl StorageInfo {
    pub fn new() -> Result<Self, sysinfo::Error> {
        let source = Disks::new_with_refreshed_list()?;
        let disks = Self::snapshot(&source, &[]);

        Ok(Self { source, disks })
    }

    pub fn update(&mut self) {
        self.source.refresh(true);
        self.disks = Self::snapshot(&self.source, &self.disks);
    }

    fn snapshot(source: &Disks, previous: &[DiskInfo]) -> Vec<DiskInfo> {
        let mut seen = HashSet::with_capacity(source.len());
        let mut disks = Vec::with_capacity(previous.len());

        let root = source
            .iter()
            .find(|disk| disk.mount_point() == Path::new("/"));
        for disk in root.into_iter().chain(source.iter()) {
            if !seen.insert(disk.name()) {
                continue;
            }

            let sampled_before = previous
                .iter()
                .any(|old| old.name == disk.name() && old.mount_point == disk.mount_point());

            disks.push(DiskInfo {
                name: disk.name().to_os_string(),
                kind: disk.kind(),
                mount_point: disk.mount_point().to_path_buf(),
                filesystem: disk.file_system().to_os_string(),
                total_space: disk.total_space(),
                available_space: disk.available_space(),
                temperature: disk_temperature(disk.name()),
                io: sampled_before.then(|| disk.usage()),
            })
        }

        disks
    }
}

fn disk_temperature(name: &OsStr) -> Option<f32> {
    // Resolves symlinks such as /dev/mapper/vg-root -> /dev/dm-0.
    let device = fs::canonicalize(name).ok()?;
    if !device.starts_with("/dev") {
        return None;
    }

    block_temperature(&Path::new(SYS_BLOCK).join(device.file_name()?))
}

/// Finds the physical drive(s) behind a block device and reads their sensor.
/// LVM, LUKS and RAID devices report the hottest drive they are built on.
fn block_temperature(block: &Path) -> Option<f32> {
    let block = fs::canonicalize(block).ok()?;

    if block.join("partition").exists() {
        return block_temperature(block.parent()?);
    }

    if let Ok(slaves) = fs::read_dir(block.join("slaves")) {
        let hottest = slaves
            .flatten()
            .filter_map(|slave| block_temperature(&slave.path()))
            .reduce(f32::max);
        if hottest.is_some() {
            return hottest;
        }
    }

    // NVMe puts hwmonN directly in the device directory, while SATA drives
    // (drivetemp module) nest it in a hwmon/ subdirectory.
    let device = block.join("device");
    hwmon_temperature(&device).or_else(|| hwmon_temperature(&device.join("hwmon")))
}

fn hwmon_temperature(dir: &Path) -> Option<f32> {
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("hwmon"))
        .find_map(|entry| {
            let raw = fs::read_to_string(entry.path().join("temp1_input")).ok()?;
            let millidegrees: f32 = raw.trim().parse().ok()?;
            Some(millidegrees / 1000.0)
        })
}
