const BYTE_UNITS: [&str; 4] = ["KiB", "MiB", "GiB", "TiB"];

pub fn bytes_to_readable(bytes: i64) -> String {
    let mut value = bytes as f64;
    let mut unit = "B";
    for next_unit in BYTE_UNITS {
        if value.abs() < 1024.0 {
            break;
        }
        value /= 1024.0;
        unit = next_unit;
    }
    format!("{value:.2} {unit}")
}

pub fn trimmed_non_empty(text: Option<&String>) -> Option<String> {
    text.map(|text| text.trim())
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_largest_unit_below_1024() {
        assert_eq!(bytes_to_readable(512), "512.00 B");
        assert_eq!(bytes_to_readable(1536), "1.50 KiB");
        assert_eq!(bytes_to_readable(-3 * 1024 * 1024), "-3.00 MiB");
        assert_eq!(bytes_to_readable(2048 * 1024_i64.pow(4)), "2048.00 TiB");
    }
}
