use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub col: usize,
}

impl Span {
    pub fn new(start: usize, end: usize, line: usize, col: usize) -> Self {
        Self { start, end, line, col }
    }

    pub fn merge(self, other: Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
            line: self.line,
            col: self.col,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub message: String,
    pub span: Span,
}

impl Diagnostic {
    pub fn new(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            span,
        }
    }

    pub fn render(&self, filename: &str, source: &str) -> String {
        let mut out = format!(
            "error: {}\n  --> {}:{}:{}\n",
            self.message, filename, self.span.line, self.span.col
        );
        if self.span.line > 0 {
            if let Some(line_str) = source.lines().nth(self.span.line - 1) {
                let line_num = self.span.line.to_string();
                let pad = " ".repeat(line_num.len());
                out.push_str(&format!("{} |\n", pad));
                out.push_str(&format!("{} | {}\n", line_num, line_str));
                let caret_offset = self.span.col.saturating_sub(1);
                let caret_len = (self.span.end.saturating_sub(self.span.start)).max(1);
                let max_len = line_str.len().saturating_sub(caret_offset).max(1);
                let carets = "^".repeat(caret_len.min(max_len));
                out.push_str(&format!("{} | {}{}\n", pad, " ".repeat(caret_offset), carets));
            }
        }
        out
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.span.line, self.span.col, self.message)
    }
}
