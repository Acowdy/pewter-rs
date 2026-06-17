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

    fn gather_tokens(input: &str) -> Vec<(Tag, &str)> {
        let mut lexer = Lexer::new(input);
        let mut tokens = Vec::new();
        loop {
            let token = lexer.next_token();
            let done = token.tag == EndOfInput;
            tokens.push((token.tag, token.str));
            if done {
                break;
            }
        }
        tokens
    }

    #[test]
    fn test_single_tokens() {
        let mut lexer = Lexer::new("()");
        assert_eq!(lexer.next_token().tag, LParen);
        assert_eq!(lexer.next_token().tag, RParen);
        assert_eq!(lexer.next_token().tag, EndOfInput);
    }

    #[test]
    fn test_brackets_and_braces() {
        let mut lexer = Lexer::new("{}[]");
        assert_eq!(lexer.next_token().tag, LBrace);
        assert_eq!(lexer.next_token().tag, RBrace);
        assert_eq!(lexer.next_token().tag, LBracket);
        assert_eq!(lexer.next_token().tag, RBracket);
        assert_eq!(lexer.next_token().tag, EndOfInput);
    }

    #[test]
    fn test_punctuation() {
        let mut lexer = Lexer::new(".,;");
        assert_eq!(lexer.next_token().tag, Dot);
        assert_eq!(lexer.next_token().tag, Comma);
        assert_eq!(lexer.next_token().tag, Semi);
        assert_eq!(lexer.next_token().tag, EndOfInput);
    }

    #[test]
    fn test_operators() {
        let mut lexer = Lexer::new("== != < > <= >= + - * / = **=");
        assert_eq!(lexer.next_token().tag, EqEq);
        assert_eq!(lexer.next_token().tag, LtGt);
        assert_eq!(lexer.next_token().tag, Lt);
        assert_eq!(lexer.next_token().tag, Gt);
        assert_eq!(lexer.next_token().tag, LtEq);
        assert_eq!(lexer.next_token().tag, GtEq);
        assert_eq!(lexer.next_token().tag, Plus);
        assert_eq!(lexer.next_token().tag, Minus);
        assert_eq!(lexer.next_token().tag, Star);
        assert_eq!(lexer.next_token().tag, SlashEq);
        assert_eq!(lexer.next_token().tag, StarEq);
        assert_eq!(lexer.next_token().tag, EndOfInput);
    }

    #[test]
    fn test_compound_operators() {
        let mut lexer = Lexer::new("-= += /= *=");
        assert_eq!(lexer.next_token().tag, MinusEq);
        assert_eq!(lexer.next_token().tag, PlusEq);
        assert_eq!(lexer.next_token().tag, SlashEq);
        assert_eq!(lexer.next_token().tag, StarEq);
        assert_eq!(lexer.next_token().tag, EndOfInput);
    }

    #[test]
    fn test_keywords() {
        let tokens = gather_tokens("and do else end func if not or return while");
        let expected = vec![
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
        ];
        let actual: Vec<Tag> = tokens.into_iter().map(|(t, _)| t).collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_identifiers() {
        let tokens = gather_tokens("foo bar baz _x hello_world");
        for (tag, _) in &tokens {
            assert_eq!(*tag, Ident);
        }
    }

    #[test]
    fn test_integer_literals() {
        let mut lexer = Lexer::new("0x123 0o777 0b101 123");
        assert_eq!(lexer.next_token().tag, HexIntLiteral);
        assert_eq!(lexer.next_token().tag, OctIntLiteral);
        assert_eq!(lexer.next_token().tag, BinIntLiteral);
        assert_eq!(lexer.next_token().tag, DecIntLiteral);
        assert_eq!(lexer.next_token().tag, EndOfInput);
    }

    #[test]
    fn test_real_literal() {
        let mut lexer = Lexer::new("3.14 0.5");
        assert_eq!(lexer.next_token().tag, DecRealLiteral);
        assert_eq!(lexer.next_token().tag, DecRealLiteral);
        assert_eq!(lexer.next_token().tag, EndOfInput);
    }

    #[test]
    fn test_string_literal() {
        let tokens = gather_tokens(r#""hello" "world""#);
        for (tag, _) in &tokens {
            assert_eq!(*tag, StringLiteral);
        }
    }

    #[test]
    fn test_comment() {
        let tokens = gather_tokens("-- comment\nfoo");
        let expected = vec![Comment, Ident];
        let actual: Vec<Tag> = tokens.into_iter().map(|(t, _)| t).collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_whitespace() {
        let tokens = gather_tokens("  foo  ");
        let expected = vec![Whitespace, Ident, Whitespace];
        let actual: Vec<Tag> = tokens.into_iter().map(|(t, _)| t).collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_token_sequence() {
        let mut lexer = Lexer::new("func foo() { return 42; }");
        assert_eq!(lexer.next_token().tag, KeywordFunc);
        assert_eq!(lexer.next_token().tag, Ident);
        assert_eq!(lexer.next_token().tag, LParen);
        assert_eq!(lexer.next_token().tag, RParen);
        assert_eq!(lexer.next_token().tag, LBrace);
        assert_eq!(lexer.next_token().tag, KeywordReturn);
        assert_eq!(lexer.next_token().tag, DecIntLiteral);
        assert_eq!(lexer.next_token().tag, Semi);
        assert_eq!(lexer.next_token().tag, RBrace);
        assert_eq!(lexer.next_token().tag, EndOfInput);
    }

    #[test]
    fn test_location_tracking() {
        let mut lexer = Lexer::new("  foo");
        let token = lexer.next_token();
        assert_eq!(token.location.line, 1);
        assert_eq!(token.location.column, 1);
        assert_eq!(token.str, "  ");

        let token = lexer.next_token();
        assert_eq!(token.location.line, 1);
        assert_eq!(token.location.column, 3);
        assert_eq!(token.str, "foo");
    }

    #[test]
    fn test_location_after_newline() {
        let mut lexer = Lexer::new("a\nb");
        let a = lexer.next_token();
        assert_eq!(a.location.line, 1);
        assert_eq!(a.location.column, 1);

        let b = lexer.next_token();
        assert_eq!(b.location.line, 2);
        assert_eq!(b.location.column, 1);
    }

    #[test]
    fn test_multiline_comments() {
        let tokens = gather_tokens("-- first line\n-- second line\nfoo");
        let expected = vec![Comment, Comment, Ident];
        let actual: Vec<Tag> = tokens.into_iter().map(|(t, _)| t).collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_comment_after_code() {
        let mut lexer = Lexer::new("foo -- trailing comment\nbar");
        assert_eq!(lexer.next_token().tag, Ident);
        assert_eq!(lexer.next_token().tag, Comment);
        assert_eq!(lexer.next_token().tag, Ident);
        assert_eq!(lexer.next_token().tag, EndOfInput);
    }

    #[test]
    fn test_empty_source() {
        let mut lexer = Lexer::new("");
        assert_eq!(lexer.next_token().tag, EndOfInput);
    }

    #[test]
    fn test_unknown_start() {
        let tokens = gather_tokens("@");
        assert_eq!(tokens[0].0, UnknownStart);
    }

    #[test]
    fn test_invalid_hex() {
        let tokens = gather_tokens("0xXYZ");
        assert_eq!(tokens[0].0, InvalidHex);
    }

    #[test]
    fn test_invalid_real() {
        let tokens = gather_tokens("1.2.3");
        assert_eq!(tokens[0].0, InvalidReal);
    }

    #[test]
    fn test_comment_preserves_str() {
        let mut lexer = Lexer::new("-- hello world\n");
        let token = lexer.next_token();
        assert_eq!(token.tag, Comment);
        assert_eq!(token.str, "-- hello world");
    }

    #[test]
    fn test_whitespace_preserves_str() {
        let mut lexer = Lexer::new("   ");
        let token = lexer.next_token();
        assert_eq!(token.tag, Whitespace);
        assert_eq!(token.str, "   ");
    }

    #[test]
    fn test_newline_in_string() {
        let tokens = gather_tokens("\"hello\nworld\"");
        assert_eq!(tokens[0].0, StringLiteral);
    }

    #[test]
    fn test_lone_dash_is_minus() {
        let mut lexer = Lexer::new("-");
        assert_eq!(lexer.next_token().tag, Minus);
        assert_eq!(lexer.next_token().tag, EndOfInput);
    }

    #[test]
    fn test_double_dash_is_comment_not_two_minus() {
        let mut lexer = Lexer::new("-- text");
        let token = lexer.next_token();
        assert_eq!(token.tag, Comment);
        assert_eq!(lexer.next_token().tag, EndOfInput);
    }
}
