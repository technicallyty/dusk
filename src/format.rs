const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];

pub fn format_size(bytes: u64) -> String {
    if bytes == 0 {
        return "    0  B".to_string();
    }

    let mut size = bytes as f64;
    let mut unit_idx = 0;

    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }

    if unit_idx == 0 {
        format!("{:5}  B", bytes)
    } else {
        format!("{:5.1} {}", size, UNITS[unit_idx])
    }
}

pub fn parse_size(s: &str) -> Option<u64> {
    let s = s.trim();
    let (num_part, unit) = if s.ends_with(|c: char| c.is_ascii_alphabetic()) {
        let split = s.len() - s.chars().rev().take_while(|c| c.is_ascii_alphabetic()).count();
        (&s[..split], s[split..].to_uppercase())
    } else {
        (s, String::new())
    };

    let num: f64 = num_part.trim().parse().ok()?;
    let multiplier: u64 = match unit.as_str() {
        "" | "B" => 1,
        "K" | "KB" => 1024,
        "M" | "MB" => 1024 * 1024,
        "G" | "GB" => 1024 * 1024 * 1024,
        "T" | "TB" => 1024 * 1024 * 1024 * 1024,
        _ => return None,
    };

    Some((num * multiplier as f64) as u64)
}

pub fn truncate_name(name: &str, max_width: usize) -> String {
    if name.len() <= max_width {
        name.to_string()
    } else if max_width <= 3 {
        name[..max_width].to_string()
    } else {
        format!("{}...", &name[..max_width - 3])
    }
}

pub fn format_count(n: u64) -> String {
    if n < 1_000 {
        return n.to_string();
    }
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}
