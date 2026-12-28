use std::{
    collections::HashSet,
    ffi::OsString,
    path::{Path, PathBuf},
};

use sysinfo::{Disk, DiskKind, DiskUsage, Disks};

#[derive(Debug)]
pub struct DiskInfo {
    pub name: OsString,
    pub kind: DiskKind,
    pub mount_point: PathBuf,
    pub filesystem: OsString,
    pub total_space: u64,
    pub available_space: u64,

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
                io: sampled_before.then(|| disk.usage()),
            })
        }

        disks
    }
}
