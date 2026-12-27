pub fn read(path: &str) -> String {
    return std::fs::read_to_string(path).expect("Could not read {path}!");
}

pub fn parse_key_int(key: String, meminfo: &String) -> u64 {
    let (found, value) = parse(&key, meminfo);

    if !found {
        return 0;
    }

    value
        .split_whitespace()
        .next()
        .and_then(|number| number.parse().ok())
        .unwrap_or(0)
}

pub fn parse_key(key: String, meminfo: &String) -> String {
    let mut result: String = String::from("");

    for line in meminfo.lines() {
        if let Some((name, value)) = line.split_once(':') {
            if name == key {
                result = value.trim().to_string();
            }
        }
    }

    if result.is_empty() {
        return String::from("Failed");
    } else {
        return result;
    }
}

fn parse(key: &String, meminfo: &String) -> (bool, String) {
    for line in meminfo.lines() {
        if let Some((name, value)) = line.split_once(':') {
            if name == key {
                return (true, value.trim().to_string());
            }
        }
    }

    return (false, String::from("null"));
}
