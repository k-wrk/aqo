use crate::span::{Diagnostic, Span};
use crate::token::{Token, TokenKind};

pub struct Lexer<'a> {
    src: &'a [u8],
    pos: usize,
    line: usize,
    col: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            src: source.as_bytes(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    pub fn tokenize(mut self) -> Result<Vec<Token>, Diagnostic> {
        let mut tokens = Vec::new();
        loop {
            self.skip_whitespace_and_comments();
            let start = self.pos;
            let line = self.line;
            let col = self.col;

            let Some(b) = self.peek() else {
                tokens.push(Token::new(TokenKind::Eof, Span::new(start, start, line, col)));
                break;
            };

            let kind = match b {
                b'(' => { self.advance(); TokenKind::LParen }
                b')' => { self.advance(); TokenKind::RParen }
                b'{' => { self.advance(); TokenKind::LBrace }
                b'#' => {
                    self.advance();
                    if self.peek() == Some(b'{') {
                        self.advance();
                        TokenKind::HashLBrace
                    } else {
                        return Err(Diagnostic::new(
                            "unexpected '#' (did you mean '#{' for a map literal?)",
                            Span::new(start, self.pos, line, col),
                        ));
                    }
                }
                b'}' => { self.advance(); TokenKind::RBrace }
                b'[' => { self.advance(); TokenKind::LBracket }
                b']' => { self.advance(); TokenKind::RBracket }
                b',' => { self.advance(); TokenKind::Comma }
                b';' => { self.advance(); TokenKind::Semi }
                b'?' => { self.advance(); TokenKind::Question }
                b'.' => {
                    self.advance();
                    if self.peek() == Some(b'.') {
                        self.advance();
                        TokenKind::DotDot
                    } else {
                        TokenKind::Dot
                    }
                }
                b'+' => {
                    self.advance();
                    if self.peek() == Some(b'=') {
                        self.advance();
                        TokenKind::PlusEq
                    } else {
                        TokenKind::Plus
                    }
                }
                b'*' => {
                    self.advance();
                    if self.peek() == Some(b'=') {
                        self.advance();
                        TokenKind::StarEq
                    } else {
                        TokenKind::Star
                    }
                }
                b'/' => {
                    self.advance();
                    if self.peek() == Some(b'=') {
                        self.advance();
                        TokenKind::SlashEq
                    } else {
                        TokenKind::Slash
                    }
                }
                b'%' => { self.advance(); TokenKind::Percent }
                b':' => {
                    self.advance();
                    if self.peek() == Some(b':') {
                        self.advance();
                        TokenKind::ColonColon
                    } else {
                        TokenKind::Colon
                    }
                }
                b'-' => {
                    self.advance();
                    if self.peek() == Some(b'>') {
                        self.advance();
                        TokenKind::Arrow
                    } else if self.peek() == Some(b'=') {
                        self.advance();
                        TokenKind::MinusEq
                    } else {
                        TokenKind::Minus
                    }
                }
                b'=' => {
                    self.advance();
                    if self.peek() == Some(b'=') {
                        self.advance();
                        TokenKind::EqEq
                    } else if self.peek() == Some(b'>') {
                        self.advance();
                        TokenKind::FatArrow
                    } else {
                        TokenKind::Eq
                    }
                }
                b'!' => {
                    self.advance();
                    if self.peek() == Some(b'=') {
                        self.advance();
                        TokenKind::BangEq
                    } else {
                        TokenKind::Bang
                    }
                }
                b'<' => {
                    self.advance();
                    if self.peek() == Some(b'=') {
                        self.advance();
                        TokenKind::LtEq
                    } else {
                        TokenKind::Lt
                    }
                }
                b'>' => {
                    self.advance();
                    if self.peek() == Some(b'=') {
                        self.advance();
                        TokenKind::GtEq
                    } else {
                        TokenKind::Gt
                    }
                }
                b'&' => {
                    self.advance();
                    if self.peek() == Some(b'&') {
                        self.advance();
                        TokenKind::AndAnd
                    } else {
                        return Err(Diagnostic::new(
                            "unexpected '&' (did you mean '&&'?)",
                            Span::new(start, self.pos, line, col),
                        ));
                    }
                }
                b'|' => {
                    self.advance();
                    if self.peek() == Some(b'>') {
                        self.advance();
                        TokenKind::PipeGt
                    } else if self.peek() == Some(b'|') {
                        self.advance();
                        TokenKind::OrOr
                    } else {
                        TokenKind::Pipe
                    }
                }
                b'"' => self.lex_string(start, line, col)?,
                c if c.is_ascii_digit() => self.lex_number(start, line, col)?,
                c if is_ident_start(c) => self.lex_ident(start),
                other => {
                    self.advance();
                    return Err(Diagnostic::new(
                        format!("unexpected character '{}'", other as char),
                        Span::new(start, self.pos, line, col),
                    ));
                }
            };

            tokens.push(Token::new(kind, Span::new(start, self.pos, line, col)));
        }
        Ok(tokens)
    }

    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn peek_next(&self) -> Option<u8> {
        self.src.get(self.pos + 1).copied()
    }

    fn advance(&mut self) -> Option<u8> {
        let b = self.src.get(self.pos).copied()?;
        self.pos += 1;
        if b == b'\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(b)
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            while let Some(b) = self.peek() {
                if b.is_ascii_whitespace() {
                    self.advance();
                } else {
                    break;
                }
            }
            if self.peek() == Some(b'/') && self.peek_next() == Some(b'/') {
                while let Some(b) = self.advance() {
                    if b == b'\n' {
                        break;
                    }
                }
                continue;
            }
            break;
        }
    }

    fn lex_string(&mut self, start: usize, line: usize, col: usize) -> Result<TokenKind, Diagnostic> {
        self.advance(); // opening '"'
        // Triple-quoted multiline/raw string: """..."""
        if self.src.get(self.pos..self.pos + 2) == Some(b"\"\"") {
            self.advance();
            self.advance();
            if self.peek() == Some(b'\n') {
                self.advance();
            }
            let mut out: Vec<u8> = Vec::new();
            while self.peek().is_some() {
                if self.src.get(self.pos..self.pos + 3) == Some(b"\"\"\"") {
                    self.advance();
                    self.advance();
                    self.advance();
                    return Ok(TokenKind::StrLit(String::from_utf8_lossy(&out).into_owned()));
                }
                if let Some(b) = self.advance() {
                    out.push(b);
                }
            }
            return Err(Diagnostic::new(
                "unterminated triple-quoted string literal",
                Span::new(start, self.pos, line, col),
            ));
        }
        let mut out: Vec<u8> = Vec::new();
        while let Some(b) = self.advance() {
            match b {
                b'"' => return Ok(TokenKind::StrLit(String::from_utf8_lossy(&out).into_owned())),
                b'\\' => {
                    let Some(esc) = self.advance() else {
                        return Err(Diagnostic::new(
                            "unterminated escape sequence in string literal",
                            Span::new(start, self.pos, line, col),
                        ));
                    };
                    match esc {
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'\\' => out.push(b'\\'),
                        b'"' => out.push(b'"'),
                        b'0' => out.push(b'\0'),
                        other => {
                            return Err(Diagnostic::new(
                                format!("unknown escape sequence '\\{}'", other as char),
                                Span::new(start, self.pos, line, col),
                            ));
                        }
                    }
                }
                b'\n' => {
                    return Err(Diagnostic::new(
                        "unterminated string literal",
                        Span::new(start, self.pos, line, col),
                    ));
                }
                ch => out.push(ch),
            }
        }
        Err(Diagnostic::new(
            "unterminated string literal",
            Span::new(start, self.pos, line, col),
        ))
    }

    fn lex_number(&mut self, start: usize, line: usize, col: usize) -> Result<TokenKind, Diagnostic> {
        let mut is_float = false;
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() || b == b'_' {
                self.advance();
            } else {
                break;
            }
        }
        if self.peek() == Some(b'.') && self.peek_next().is_some_and(|c| c.is_ascii_digit()) {
            is_float = true;
            self.advance();
            while let Some(b) = self.peek() {
                if b.is_ascii_digit() || b == b'_' {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        let raw = std::str::from_utf8(&self.src[start..self.pos])
            .unwrap_or("")
            .replace('_', "");
        if is_float {
            let v: f64 = raw.parse().map_err(|_| {
                Diagnostic::new(
                    format!("invalid float literal '{}'", raw),
                    Span::new(start, self.pos, line, col),
                )
            })?;
            Ok(TokenKind::FloatLit(v))
        } else {
            let v: i64 = raw.parse().map_err(|_| {
                Diagnostic::new(
                    format!("invalid integer literal '{}'", raw),
                    Span::new(start, self.pos, line, col),
                )
            })?;
            Ok(TokenKind::IntLit(v))
        }
    }

    fn lex_ident(&mut self, start: usize) -> TokenKind {
        while let Some(b) = self.peek() {
            if is_ident_continue(b) {
                self.advance();
            } else {
                break;
            }
        }
        let text = std::str::from_utf8(&self.src[start..self.pos]).unwrap_or("");
        match text {
            "import" => TokenKind::Import,
            "extern" => TokenKind::Extern,
            "test" => TokenKind::Test,
            "fn" => TokenKind::Fn,
            "struct" => TokenKind::Struct,
            "union" => TokenKind::Union,
            "let" => TokenKind::Let,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            "while" => TokenKind::While,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "return" => TokenKind::Return,
            "match" => TokenKind::Match,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            _ => TokenKind::Ident(text.to_string()),
        }
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
