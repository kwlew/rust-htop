use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const HWMON: &str = "/sys/class/hwmon";

#[derive(Debug)]
pub struct Fan {
    pub label: String,
    pub rpm: Option<u32>,
    path: PathBuf,
}

#[derive(Debug)]
pub struct FanInfo {
    fans: Vec<Fan>,
}

impl FanInfo {
    pub fn new() -> io::Result<Self> {
        Self::discover(Path::new(HWMON))
    }

    pub fn update(&mut self) {
        for fan in &mut self.fans {
            fan.rpm = read_rpm(&fan.path);
        }
    }

    pub fn fans(&self) -> &[Fan] {
        &self.fans
    }

    pub fn rescan(&mut self) -> io::Result<()> {
        *self = Self::new()?;
        Ok(())
    }

    fn discover(root: &Path) -> io::Result<Self> {
        let mut fans = Vec::new();

        for entry in fs::read_dir(root)? {
            let dir = entry?.path();

            let Ok(files) = fs::read_dir(&dir) else {
                continue;
            };
            let driver = read_text(&dir.join("name")).unwrap_or_default();

            for file in files.flatten() {
                let name = file.file_name();
                let Some(name) = name.to_str() else {
                    continue;
                };
                let Some(channel) = fan_channel(name) else {
                    continue;
                };

                let path = file.path();
                fans.push(Fan {
                    label: fan_label(&dir, &driver, channel),
                    rpm: read_rpm(&path),
                    path,
                });
            }
        }

        fans.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(Self { fans })
    }
}

fn fan_channel(name: &str) -> Option<u32> {
    let digits = name.strip_prefix("fan")?.strip_suffix("_input")?;
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u32>().ok().filter(|&n| n > 0)
}

fn fan_label(dir: &Path, driver: &str, channel: u32) -> String {
    let label_path = dir.join(format!("fan{channel}_label"));
    if let Some(label) = read_text(&label_path) {
        return label;
    }

    match (driver, channel) {
        ("acer", 1) => "CPU fan".to_owned(),
        ("acer", 2) => "GPU fan".to_owned(),
        ("", _) => format!("{} fan{channel}", dir.display()),
        _ => format!("{driver} fan{channel}"),
    }
}

fn read_text(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn read_rpm(path: &Path) -> Option<u32> {
    let raw = fs::read_to_string(path).ok()?;

    raw.trim().parse().ok()
}
