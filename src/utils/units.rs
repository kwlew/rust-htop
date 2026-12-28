pub fn to_gigabits(bytes: u64) -> f64 {
    return bytes as f64 / 1024f64.powf(3.0);
}
