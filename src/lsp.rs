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
                    r#"{{"jsonrpc":"2.0","id":{},"result":{{"capabilities":{{"textDocumentSync":1}},"serverInfo":{{"name":"aqo-lsp","version":"0.1.0"}}}}}}"#,
                    id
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
