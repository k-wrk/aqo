use crate::span::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Keywords
    Import,
    Extern,
    Test,
    Fn,
    Struct,
    Union,
    Let,
    If,
    Else,
    For,
    In,
    While,
    Return,
    Match,
    True,
    False,
    Break,
    Continue,

    // Identifiers & Literals
    Ident(String),
    IntLit(i64),
    FloatLit(f64),
    StrLit(String),

    // Operators & Punctuation
    LParen,    // (
    RParen,    // )
    LBrace,    // {
    HashLBrace,// #{
    RBrace,    // }
    LBracket,  // [
    RBracket,  // ]
    Comma,     // ,
    Colon,     // :
    ColonColon,// ::
    Semi,      // ;
    Dot,       // .
    DotDot,    // ..
    Question,  // ?
    Pipe,      // |
    Arrow,     // ->
    FatArrow,  // =>
    PipeGt,    // |>

    Plus,      // +
    PlusEq,    // +=
    Minus,     // -
    MinusEq,   // -=
    Star,      // *
    StarEq,    // *=
    Slash,     // /
    SlashEq,   // /=
    Percent,   // %

    Eq,        // =
    EqEq,      // ==
    BangEq,    // !=
    Lt,        // <
    LtEq,      // <=
    Gt,        // >
    GtEq,      // >=
    AndAnd,    // &&
    OrOr,      // ||
    Bang,      // !

    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }
}
