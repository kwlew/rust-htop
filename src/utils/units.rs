pub fn to_gigabits(bytes: u64) -> f64 {
    return bytes as f64 / 1024f64.powf(3.0);
}

pub fn to_megabits(bytes: u64) -> f64 {
    return bytes as f64 / 1024f64.powf(2.0);
}

pub fn to_farenheit(celsius: f64) -> f64 {
    return celsius * 9.0 / 5.0 + 32.0;
}
