pub fn to_gigabits(bytes: u64) -> f64 {
    return bytes as f64 / 1024f64.powf(3.0);
}

pub fn to_megabits(bytes: u64) -> f64 {
    return bytes as f64 / 1024f64.powf(2.0);
}

pub fn to_farenheit(celsius: f64) -> f64 {
    return celsius * 9.0 / 5.0 + 32.0;
}


/// Formats a transfer rate with the largest unit that keeps it readable.
pub fn format_rate(bytes_per_second: f64) -> String {
    let mut value = bytes_per_second;
    for unit in ["B/s", "KiB/s", "MiB/s"] {
        if value < 1000.0 {
            let decimals = if unit == "B/s" { 0 } else { 1 };
            return format!("{value:.decimals$} {unit}");
        }
        value /= 1024.0;
    }
    format!("{value:.1} GiB/s")
}
