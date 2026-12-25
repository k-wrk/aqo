use std::fs::OpenOptions;
use std::io::Write;

pub fn is_dry_run() -> bool {
    std::env::var("AQO_DRY_RUN")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn is_headless() -> bool {
    std::env::var("AQO_HEADLESS")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn sample_limit() -> Option<i64> {
    std::env::var("AQO_SAMPLE")
        .ok()
        .and_then(|v| v.trim().parse::<i64>().ok())
        .filter(|&n| n > 0)
}

pub fn dlq_path() -> String {
    std::env::var("AQO_DLQ_PATH")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "rejected.ndjson".to_string())
}

pub fn dlq_write(record: String) -> Result<(), String> {
    if is_dry_run() {
        return Ok(());
    }
    let path = dlq_path();
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("dlq_write('{}') failed: {}", path, e))?;
    f.write_all(format!("{}\n", record).as_bytes())
        .map_err(|e| format!("dlq_write('{}') failed: {}", path, e))
}

pub fn mask_secret(value: String) -> String {
    let chars: Vec<char> = value.chars().collect();
    if chars.len() <= 4 {
        return "****".to_string();
    }
    let prefix: String = chars[..2].iter().collect();
    let suffix: String = chars[chars.len() - 2..].iter().collect();
    format!("{}****{}", prefix, suffix)
}

#[cfg(test)]
mod tests {
    use super::mask_secret;

    #[test]
    fn test_mask_secret() {
        assert_eq!(mask_secret(String::new()), "****");
        assert_eq!(mask_secret("abcd".into()), "****");
        assert_eq!(mask_secret("sk_live_123456".into()), "sk****56");
    }
}
