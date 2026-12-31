use std::io::{self, BufRead, Write};

use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::span::Diagnostic;
use crate::typeck::TypeChecker;

/// Minimal zero-dependency LSP server over stdio (JSON-RPC 2.0)
/// Publishes live lexer, parser, and typeck diagnostics on didOpen / didChange.
pub fn run_lsp() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();

    while let Some(body) = read_message(&mut reader) {
        let method = extract_json_string(&body, "method").unwrap_or_default();
        match method.as_str() {
            "initialize" => {
                let id = extract_json_id(&body).unwrap_or_else(|| "1".to_string());
                let resp = format!(
                    r#"{{"jsonrpc":"2.0","id":{},"result":{{"capabilities":{{"textDocumentSync":1,"completionProvider":{{"triggerCharacters":[":","/"]}}}},"serverInfo":{{"name":"aqo-lsp","version":"0.5.0"}}}}}}"#,
                    id
                );
                let _ = write_message(&mut writer, &resp);
            }
            "textDocument/completion" => {
                let id = extract_json_id(&body).unwrap_or_else(|| "1".to_string());
                let items = std_completions_json();
                let resp = format!(
                    r#"{{"jsonrpc":"2.0","id":{},"result":{{"isIncomplete":false,"items":{}}}}}"#,
                    id, items
                );
                let _ = write_message(&mut writer, &resp);
            }
            "shutdown" => {
                let id = extract_json_id(&body).unwrap_or_else(|| "1".to_string());
                let resp = format!(r#"{{"jsonrpc":"2.0","id":{},"result":null}}"#, id);
                let _ = write_message(&mut writer, &resp);
            }
            "exit" => break,
            "textDocument/didOpen" | "textDocument/didChange" => {
                if let (Some(uri), Some(text)) = (
                    extract_json_string(&body, "uri"),
                    extract_json_string(&body, "text"),
                ) {
                    let diag = check_source_for_lsp(&text);
                    let diag_json = match diag {
                        Some(d) => {
                            let line = d.span.line.saturating_sub(1);
                            let col = d.span.col.saturating_sub(1);
                            let msg = escape_json(&d.message);
                            format!(
                                r#"[{{"range":{{"start":{{"line":{l},"character":{c}}},"end":{{"line":{l},"character":{e}}}}},"severity":1,"source":"aqo","message":"{m}"}}]"#,
                                l = line,
                                c = col,
                                e = col + 1,
                                m = msg
                            )
                        }
                        None => "[]".to_string(),
                    };
                    let notif = format!(
                        r#"{{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{{"uri":"{}","diagnostics":{}}}}}"#,
                        escape_json(&uri),
                        diag_json
                    );
                    let _ = write_message(&mut writer, &notif);
                }
            }
            _ => {}
        }
    }
}

fn check_source_for_lsp(source: &str) -> Option<Diagnostic> {
    let tokens = match Lexer::new(source).tokenize() {
        Ok(t) => t,
        Err(d) => return Some(d),
    };
    let program = match Parser::new(tokens).parse_program() {
        Ok(p) => p,
        Err(d) => return Some(d),
    };
    match TypeChecker::check(program) {
        Ok(_) => None,
        Err(d) => Some(d),
    }
}

fn read_message<R: BufRead>(reader: &mut R) -> Option<String> {
    let mut content_len: usize = 0;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).ok()?;
        if n == 0 {
            return None;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some(rest) = trimmed.strip_prefix("Content-Length:") {
            content_len = rest.trim().parse().ok()?;
        }
    }
    let mut buf = vec![0u8; content_len];
    reader.read_exact(&mut buf).ok()?;
    String::from_utf8(buf).ok()
}

fn write_message<W: Write>(writer: &mut W, body: &str) -> io::Result<()> {
    write!(writer, "Content-Length: {}\r\n\r\n{}", body.len(), body)?;
    writer.flush()
}

fn extract_json_id(json: &str) -> Option<String> {
    let idx = json.find("\"id\"")?;
    let rest = &json[idx + 4..];
    let colon = rest.find(':')?;
    let val = rest[colon + 1..].trim_start();
    let end = val.find(|c: char| c == ',' || c == '}' || c.is_whitespace()).unwrap_or(val.len());
    Some(val[..end].to_string())
}

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    let val = rest[colon + 1..].trim_start();
    if !val.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = val[1..].chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                other => out.push(other),
            },
            other => out.push(other),
        }
    }
    None
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

fn std_completions_json() -> String {
    let entries: &[(&str, &str)] = &[
        ("std/str", "String manipulation & parsing"),
        ("std/slice", "Copy-on-Write slice combinators & analytics"),
        ("std/map", "Copy-on-Write Map[string, V]"),
        ("std/fs", "File I/O, globbing & O(1) streaming"),
        ("std/io", "stdin / stdout / stderr"),
        ("std/env", "CLI args, env vars & .env loading"),
        ("std/path", "Cross-platform path helpers"),
        ("std/csv", "Typed CSV decode/encode & streaming"),
        ("std/json", "Typed JSON encode/decode, paths & streaming"),
        ("std/toml", "Typed TOML decode/encode"),
        ("std/yaml", "Typed YAML decode/encode"),
        ("std/regex", "Linear-time regular expressions"),
        ("std/hash", "SHA-256 & FNV-1a hashing"),
        ("std/base64", "RFC-4648 Base64 encode/decode"),
        ("std/id", "ULID & UUIDv4 generators"),
        ("std/time", "Unix ms, ISO-8601 & sleep_ms"),
        ("std/math", "Numeric utilities"),
        ("std/http", "HTTP GET/POST/request client"),
        ("std/sqlite", "Embedded SQLite queries"),
        ("std/runner", "ETL runner, DLQ, dry-run & retry"),
        ("std/tui", "Terminal UI styling, layouts, prompts & event loop"),
        ("json::encode", "(T) -> string"),
        ("json::encode_pretty", "(T) -> string"),
        ("json::decode", "(string) -> Result[T, string]"),
        ("json::stream_ndjson", "(string, |string| -> unit) -> Result[unit, string]"),
        ("csv::decode", "(string, string) -> Result[Slice[T], string]"),
        ("csv::encode", "(Slice[T], string) -> Result[string, string]"),
        ("csv::stream_file", "(string, string, |Map[string, string]| -> unit) -> Result[unit, string]"),
        ("slice::filter", "(Slice[T], |T| -> bool) -> Slice[T]"),
        ("slice::map", "(Slice[T], |T| -> U) -> Slice[U]"),
        ("slice::partition", "(Slice[T], |T| -> bool) -> (Slice[T], Slice[T])"),
        ("slice::zip", "(Slice[T], Slice[U]) -> Slice[(T, U)]"),
        ("slice::sort_by", "(Slice[T], |T| -> int) -> Slice[T]"),
        ("slice::sort_desc_by", "(Slice[T], |T| -> int) -> Slice[T]"),
        ("runner::retry", "(int, int, || Result[T, E]) -> Result[T, E]"),
        ("time::sleep_ms", "(int) -> unit"),
        ("time::now_iso", "() -> string"),
        ("id::ulid", "() -> string"),
        ("env::load_dotenv", "(string) -> Result[unit, string]"),
        ("env::require", "(string) -> Result[string, string]"),
    ];
    let items: Vec<String> = entries
        .iter()
        .map(|(label, detail)| {
            format!(
                r#"{{"label":"{}","kind":3,"detail":"{}"}}"#,
                escape_json(label),
                escape_json(detail)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}
