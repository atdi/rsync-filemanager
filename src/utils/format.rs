/// Format a byte count into a human-readable string (e.g., "1.5 MB").
pub fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    if bytes == 0 {
        return "0 B".to_string();
    }
    let mut size = bytes as f64;
    let mut unit_idx = 0;
    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    if unit_idx == 0 {
        format!("{} {}", bytes, UNITS[unit_idx])
    } else {
        format!("{:.1} {}", size, UNITS[unit_idx])
    }
}

/// Format a Unix timestamp into a human-readable date string.
pub fn format_timestamp(ts: Option<i64>) -> String {
    match ts {
        Some(t) => {
            let dt = chrono::DateTime::from_timestamp(t, 0);
            match dt {
                Some(d) => d.format("%Y-%m-%d %H:%M").to_string(),
                None => "-".to_string(),
            }
        }
        None => "-".to_string(),
    }
}
