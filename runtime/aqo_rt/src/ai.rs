use serde_json::{json, Value};

fn resolve_base_url(url: String) -> String {
    let u = url.trim();
    if !u.is_empty() {
        return u.trim_end_matches('/').to_string();
    }
    std::env::var("AI_BASE_URL")
        .unwrap_or_else(|_| "http://localhost:11434/v1".to_string())
        .trim_end_matches('/')
        .to_string()
}

fn post_ai(endpoint: &str, body: String, api_key: &str) -> Result<String, String> {
    if api_key.trim().is_empty() {
        crate::http::post_json(endpoint.to_string(), body)
    } else {
        crate::http::post_json_auth(endpoint.to_string(), body, api_key.to_string())
    }
}

fn extract_json_block(s: &str) -> String {
    let trimmed = s.trim();
    let stripped = if let Some(rest) = trimmed.strip_prefix("```") {
        let rest = rest.trim_start_matches("json").trim_start_matches("JSON").trim();
        rest.strip_suffix("```").unwrap_or(rest).trim()
    } else {
        trimmed
    };
    if let (Some(start), Some(end)) = (stripped.find('{'), stripped.rfind('}')) {
        if end >= start {
            return stripped[start..=end].to_string();
        }
    }
    stripped.to_string()
}

pub fn chat(
    model: String,
    prompt: String,
    system: String,
    url: String,
    api_key: String,
) -> Result<String, String> {
    let base = resolve_base_url(url);
    let endpoint = format!("{}/chat/completions", base);
    let mut messages = Vec::new();
    if !system.trim().is_empty() {
        messages.push(json!({ "role": "system", "content": system }));
    }
    messages.push(json!({ "role": "user", "content": prompt }));
    let payload = json!({
        "model": model,
        "messages": messages,
    });
    let raw = post_ai(&endpoint, payload.to_string(), &api_key)?;
    let parsed: Value = serde_json::from_str(&raw).map_err(|e| format!("invalid AI response JSON: {}", e))?;
    parsed["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| format!("missing choices[0].message.content in response: {}", raw))
}

pub fn extract<T: serde::de::DeserializeOwned>(
    model: String,
    prompt: String,
    system: String,
    url: String,
    api_key: String,
    retries: i64,
) -> Result<T, String> {
    let base = resolve_base_url(url);
    let endpoint = format!("{}/chat/completions", base);
    let sys = if system.trim().is_empty() {
        "Respond ONLY with valid JSON matching the requested schema.".to_string()
    } else {
        system
    };
    let mut messages = vec![
        json!({ "role": "system", "content": sys }),
        json!({ "role": "user", "content": prompt }),
    ];
    let max_attempts = retries.max(0) + 1;
    let mut last_err = String::new();

    for attempt in 0..max_attempts {
        let payload = json!({
            "model": model,
            "messages": messages,
            "response_format": { "type": "json_object" },
        });
        let raw = post_ai(&endpoint, payload.to_string(), &api_key)?;
        let parsed: Value =
            serde_json::from_str(&raw).map_err(|e| format!("invalid AI response JSON: {}", e))?;
        let content = parsed["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| format!("missing choices[0].message.content in response: {}", raw))?;
        let cleaned = extract_json_block(content);
        match serde_json::from_str::<T>(&cleaned) {
            Ok(val) => return Ok(val),
            Err(e) => {
                last_err = format!("schema decode failed: {} (raw: {})", e, cleaned);
                if attempt + 1 < max_attempts {
                    messages.push(json!({ "role": "assistant", "content": content }));
                    messages.push(json!({
                        "role": "user",
                        "content": format!("Your previous JSON failed validation: {}. Fix it and respond ONLY with valid JSON.", e)
                    }));
                }
            }
        }
    }
    Err(last_err)
}

pub fn embed(
    model: String,
    text: String,
    url: String,
    api_key: String,
) -> Result<Vec<f64>, String> {
    let base = resolve_base_url(url);
    let endpoint = format!("{}/embeddings", base);
    let payload = json!({
        "model": model,
        "input": text,
    });
    let raw = post_ai(&endpoint, payload.to_string(), &api_key)?;
    let parsed: Value = serde_json::from_str(&raw).map_err(|e| format!("invalid embeddings JSON: {}", e))?;
    let arr = parsed["data"][0]["embedding"]
        .as_array()
        .ok_or_else(|| format!("missing data[0].embedding in response: {}", raw))?;
    let mut out = Vec::with_capacity(arr.len());
    for v in arr {
        out.push(v.as_f64().unwrap_or(0.0));
    }
    Ok(out)
}

pub fn similarity(a: Vec<f64>, b: Vec<f64>) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    let mut dot = 0.0;
    let mut na = 0.0;
    let mut nb = 0.0;
    for i in 0..n {
        dot += a[i] * b[i];
        na += a[i] * a[i];
        nb += b[i] * b[i];
    }
    let denom = na.sqrt() * nb.sqrt();
    if denom == 0.0 {
        0.0
    } else {
        dot / denom
    }
}

pub fn chunk_text(text: String, max_chars: i64, overlap: i64) -> Vec<String> {
    let max_c = max_chars.max(1) as usize;
    let ov = overlap.max(0).min(max_chars.max(1) - 1) as usize;
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return Vec::new();
    }
    let step = (max_c - ov).max(1);
    let mut out = Vec::new();
    let mut start = 0usize;
    while start < chars.len() {
        let end = (start + max_c).min(chars.len());
        out.push(chars[start..end].iter().collect());
        if end >= chars.len() {
            break;
        }
        start += step;
    }
    out
}

pub fn estimate_tokens(text: String) -> i64 {
    let len = text.chars().count() as i64;
    if len == 0 {
        0
    } else {
        (len + 3) / 4
    }
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_esc = false;
    for ch in s.chars() {
        if in_esc {
            if ch == 'm' || ch == 'K' || ch == 'J' || ch == 'H' {
                in_esc = false;
            }
        } else if ch == '\x1b' {
            in_esc = true;
        } else {
            out.push(ch);
        }
    }
    out
}

pub fn compact(text: String) -> String {
    let clean = strip_ansi(&text);
    let mut out: Vec<String> = Vec::new();
    let mut prev: Option<String> = None;
    let mut repeat_count: usize = 0;

    let flush_repeats = |out: &mut Vec<String>, count: &mut usize| {
        if *count > 0 {
            out.push(format!("... (repeated {}x)", *count + 1));
            *count = 0;
        }
    };

    for raw_line in clean.lines() {
        let collapsed: String = raw_line.split_whitespace().collect::<Vec<_>>().join(" ");
        if collapsed.is_empty() {
            continue;
        }
        if prev.as_deref() == Some(collapsed.as_str()) {
            repeat_count += 1;
        } else {
            flush_repeats(&mut out, &mut repeat_count);
            out.push(collapsed.clone());
            prev = Some(collapsed);
        }
    }
    flush_repeats(&mut out, &mut repeat_count);
    out.join("\n")
}

pub fn truncate_tokens(text: String, max_tokens: i64) -> String {
    let max_chars = (max_tokens.max(1) * 4) as usize;
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return text;
    }
    let marker = "\n... [truncated] ...\n";
    let budget = max_chars.saturating_sub(marker.len());
    if budget < 8 {
        return chars[..max_chars].iter().collect();
    }
    let head = budget / 2;
    let tail = budget - head;
    let head_s: String = chars[..head].iter().collect();
    let tail_s: String = chars[chars.len() - tail..].iter().collect();
    format!("{}{}{}", head_s, marker, tail_s)
}

fn prune_json_value(v: Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (k, val) in map {
                let pruned = prune_json_value(val);
                let is_empty_str = matches!(&pruned, Value::String(s) if s.is_empty());
                if !pruned.is_null() && !is_empty_str {
                    out.insert(k, pruned);
                }
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.into_iter().map(prune_json_value).collect()),
        other => other,
    }
}

pub fn compact_json(json_str: String) -> String {
    match serde_json::from_str::<Value>(&json_str) {
        Ok(v) => serde_json::to_string(&prune_json_value(v)).unwrap_or(json_str),
        Err(_) => json_str,
    }
}

#[cfg(feature = "sqlite")]
fn ensure_cache_table(cache_db: &str) -> Result<(), String> {
    let _ = crate::sqlite::exec(
        cache_db.to_string(),
        "CREATE TABLE IF NOT EXISTS ai_cache (cache_key TEXT PRIMARY KEY, tag TEXT NOT NULL, response TEXT NOT NULL, created_at INTEGER NOT NULL);".to_string(),
    )?;
    Ok(())
}

#[cfg(feature = "sqlite")]
pub fn chat_cached(
    cache_db: String,
    model: String,
    prompt: String,
    system: String,
    url: String,
    api_key: String,
    tag: String,
    expire: i64,
) -> Result<String, String> {
    ensure_cache_table(&cache_db)?;
    let key_input = format!("{}|{}|{}|{}", model, system, prompt, tag);
    let cache_key = crate::hash::sha256(key_input);
    let now_secs = crate::time::now_unix_ms() / 1000;

    let rows = crate::sqlite::query_json(
        cache_db.clone(),
        "SELECT response, created_at FROM ai_cache WHERE cache_key = ?1;".to_string(),
        vec![cache_key.clone()],
    )?;
    if let Some(first) = rows.first() {
        if let Ok(v) = serde_json::from_str::<Value>(first) {
            let created_at = v["created_at"].as_i64().unwrap_or(0);
            let expired = expire > 0 && (now_secs - created_at) > expire;
            if !expired {
                if let Some(resp) = v["response"].as_str() {
                    return Ok(resp.to_string());
                }
            }
        }
    }

    let response = chat(model, prompt, system, url, api_key)?;
    let _ = crate::sqlite::exec_params(
        cache_db,
        "INSERT OR REPLACE INTO ai_cache (cache_key, tag, response, created_at) VALUES (?1, ?2, ?3, ?4);".to_string(),
        vec![cache_key, tag, response.clone(), now_secs.to_string()],
    )?;
    Ok(response)
}

#[cfg(feature = "sqlite")]
pub fn cache_clear(cache_db: String) -> Result<i64, String> {
    ensure_cache_table(&cache_db)?;
    crate::sqlite::exec(cache_db, "DELETE FROM ai_cache;".to_string())
}

#[cfg(feature = "sqlite")]
pub fn cache_clear_tag(cache_db: String, tag: String) -> Result<i64, String> {
    ensure_cache_table(&cache_db)?;
    crate::sqlite::exec_params(
        cache_db,
        "DELETE FROM ai_cache WHERE tag = ?1;".to_string(),
        vec![tag],
    )
}
