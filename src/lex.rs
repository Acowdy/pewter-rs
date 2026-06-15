//! Lexical elements and token scanning

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Tag {
    EndOfInput,

    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,

    Comma,
    Dot,
    Semi,

    Eq,
    EqEq,
    Gt,
    GtEq,
    Lt,
    LtEq,
    LtGt,
    Minus,
    MinusEq,
    Plus,
    PlusEq,
    Slash,
    SlashEq,
    Star,
    StarEq,

    KeywordAnd,
    KeywordDo,
    KeywordElse,
    KeywordEnd,
    KeywordFunc,
    KeywordIf,
    KeywordNot,
    KeywordOr,
    KeywordReturn,
    KeywordWhile,

    Ident,

    HexIntLiteral,
    OctIntLiteral,
    BinIntLiteral,
    DecIntLiteral,
    DecRealLiteral,

    StringLiteral,

    Comment,
    Whitespace,

    UnknownStart,
    InvalidHex,
    InvalidReal,
}

use Tag::*;

#[derive(Debug, Copy, Clone)]
pub struct Location {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Copy, Clone)]
pub struct Token<'s> {
    pub tag: Tag,
    pub location: Location,
    pub str: &'s str,
}

#[derive(Clone)]
pub struct Lexer<'s> {
    source: &'s str,
    location: Location,
}

impl<'s> Lexer<'s> {
    pub fn new(source: &'s str) -> Self {
        Self {
            source,
            location: Location { line: 1, column: 1 },
        }
    }

    pub fn next_token(&mut self) -> Token<'s> {
        unimplemented!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
