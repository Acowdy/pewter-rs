use logos::{Lexer, Logos};

// TODO: proper error handling during lexing
// TODO: Track position of tokens in file with Logos extras

#[derive(Logos, Debug, Copy, Clone, PartialEq, Eq)]
pub enum Token<'s> {
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,

    #[token(",")]
    Comma,
    #[token(";")]
    Semi,
    #[token(":")]
    Colon,
    #[token(".")]
    Dot,

    #[token("=")]
    Eq,
    #[token("==")]
    EqEq,
    #[token(">")]
    Gt,
    #[token(">=")]
    GtEq,
    #[token("<")]
    Lt,
    #[token("<=")]
    LtEq,
    #[token("<>")]
    LtGt,
    #[token("+")]
    Plus,
    #[token("+=")]
    PlusEq,
    #[token("-")]
    Minus,
    #[token("-=")]
    MinusEq,
    #[token("*")]
    Star,
    #[token("*=")]
    StarEq,
    #[token("/")]
    Slash,
    #[token("/=")]
    SlashEq,
    #[token("&")]
    Amp,
    #[token("|")]
    Bar,
    #[token("^")]
    Caret,
    #[token("~")]
    Tilde,

    #[token("and")]
    And,
    #[token("else")]
    Else,
    #[token("elseif")]
    Elseif,
    #[token("end")]
    End,
    #[token("func")]
    Func,
    #[token("if")]
    If,
    #[token("not")]
    Not,
    #[token("or")]
    Or,
    #[token("return")]
    Return,
    #[token("true")]
    True,
    #[token("false")]
    False,
    #[token("while")]
    While,

    #[regex(r"\$?[_a-zA-Z][_a-zA-Z0-9]*")]
    Identifier(&'s str),
    #[regex(r#""[^\n"]*""#)]
    StringLiteral(&'s str),
    #[regex(r"0|[1-9][0-9]*")]
    DecIntLiteral(&'s str),
    #[regex(r"0[xX][0-9a-fA-F]+")]
    HexIntLiteral(&'s str),
    #[regex(r"0[oO][0-7]+")]
    OctIntLiteral(&'s str),
    #[regex(r"0[bB][01]+")]
    BinIntLiteral(&'s str),
    #[regex(r"(0|[1-9][0-9]*)(\.[0-9]+)?([eE][-+]?[0-9]+)?", priority = 1)]
    RealLiteral(&'s str),
    #[regex("--[^\n]*", allow_greedy = true)]
    Comment(&'s str),
    #[regex("[ \t\r]+")]
    Whitespace,
    #[regex("\n+")]
    Newline,
}

use std::fmt;

impl<'s> fmt::Display for Token<'s> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::LBracket => write!(f, "["),
            Token::RBracket => write!(f, "]"),
            Token::LBrace => write!(f, "{{"),
            Token::RBrace => write!(f, "}}"),
            Token::Comma => write!(f, ","),
            Token::Semi => write!(f, ";"),
            Token::Colon => write!(f, ":"),
            Token::Dot => write!(f, "."),
            Token::Eq => write!(f, "="),
            Token::EqEq => write!(f, "=="),
            Token::Gt => write!(f, ">"),
            Token::GtEq => write!(f, ">="),
            Token::Lt => write!(f, "<"),
            Token::LtEq => write!(f, "<="),
            Token::LtGt => write!(f, "<>"),
            Token::Plus => write!(f, "+"),
            Token::PlusEq => write!(f, "+="),
            Token::Minus => write!(f, "-"),
            Token::MinusEq => write!(f, "-="),
            Token::Star => write!(f, "*"),
            Token::StarEq => write!(f, "*="),
            Token::Slash => write!(f, "/"),
            Token::SlashEq => write!(f, "/="),
            Token::Amp => write!(f, "&"),
            Token::Bar => write!(f, "|"),
            Token::Caret => write!(f, "^"),
            Token::Tilde => write!(f, "~"),
            Token::And => write!(f, "and"),
            Token::Else => write!(f, "else"),
            Token::Elseif => write!(f, "elseif"),
            Token::End => write!(f, "end"),
            Token::Func => write!(f, "func"),
            Token::If => write!(f, "if"),
            Token::Not => write!(f, "not"),
            Token::Or => write!(f, "or"),
            Token::Return => write!(f, "return"),
            Token::True => write!(f, "true"),
            Token::False => write!(f, "false"),
            Token::While => write!(f, "while"),
            Token::Identifier(s) => write!(f, "identifier '{}'", s),
            Token::StringLiteral(s) => write!(f, "literal {}", s),
            Token::DecIntLiteral(s) => write!(f, "literal {}", s),
            Token::HexIntLiteral(s) => write!(f, "literal {}", s),
            Token::OctIntLiteral(s) => write!(f, "literal {}", s),
            Token::BinIntLiteral(s) => write!(f, "literal {}", s),
            Token::RealLiteral(s) => write!(f, "literal {}", s),
            Token::Comment(s) => write!(f, "comment '{}'", s),
            Token::Whitespace => write!(f, "whitespace"),
            Token::Newline => write!(f, r"newline"),
        }
    }
}

pub fn tokenize<'s>(source: &'s str) -> Lexer<'s, Token<'s>> {
    Token::lexer(source)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex_single<'s>(source: &'s str) -> Token<'s> {
        tokenize(source).next().unwrap().unwrap()
    }

    #[test]
    fn test_parse_punctuation() {
        assert_eq!(lex_single(","), Token::Comma);
        assert_eq!(lex_single(";"), Token::Semi);
        assert_eq!(lex_single("."), Token::Dot);
        assert_eq!(lex_single(":"), Token::Colon);
    }

    #[test]
    fn test_parse_parentheses() {
        assert_eq!(lex_single("("), Token::LParen);
        assert_eq!(lex_single(")"), Token::RParen);
        assert_eq!(lex_single("["), Token::LBracket);
        assert_eq!(lex_single("]"), Token::RBracket);
        assert_eq!(lex_single("{"), Token::LBrace);
        assert_eq!(lex_single("}"), Token::RBrace);
    }

    #[test]
    fn test_parse_basic_operators() {
        assert_eq!(lex_single("="), Token::Eq);
        assert_eq!(lex_single("+"), Token::Plus);
        assert_eq!(lex_single("-"), Token::Minus);
        assert_eq!(lex_single("*"), Token::Star);
        assert_eq!(lex_single("/"), Token::Slash);
        assert_eq!(lex_single("&"), Token::Amp);
        assert_eq!(lex_single("|"), Token::Bar);
        assert_eq!(lex_single("^"), Token::Caret);
        assert_eq!(lex_single("~"), Token::Tilde);
    }

    #[test]
    fn test_parse_comparison_operators() {
        assert_eq!(lex_single("=="), Token::EqEq);
        assert_eq!(lex_single(">"), Token::Gt);
        assert_eq!(lex_single(">="), Token::GtEq);
        assert_eq!(lex_single("<"), Token::Lt);
        assert_eq!(lex_single("<="), Token::LtEq);
        assert_eq!(lex_single("<>"), Token::LtGt);
    }

    #[test]
    fn test_parse_assignment_operators() {
        assert_eq!(lex_single("+="), Token::PlusEq);
        assert_eq!(lex_single("-="), Token::MinusEq);
        assert_eq!(lex_single("*="), Token::StarEq);
        assert_eq!(lex_single("/="), Token::SlashEq);
    }

    #[test]
    fn test_parse_keywords() {
        assert_eq!(lex_single("and"), Token::And);
        assert_eq!(lex_single("else"), Token::Else);
        assert_eq!(lex_single("elseif"), Token::Elseif);
        assert_eq!(lex_single("end"), Token::End);
        assert_eq!(lex_single("func"), Token::Func);
        assert_eq!(lex_single("if"), Token::If);
        assert_eq!(lex_single("not"), Token::Not);
        assert_eq!(lex_single("or"), Token::Or);
        assert_eq!(lex_single("return"), Token::Return);
        assert_eq!(lex_single("true"), Token::True);
        assert_eq!(lex_single("false"), Token::False);
        assert_eq!(lex_single("while"), Token::While);
    }

    #[test]
    fn test_parse_identifiers() {
        assert_eq!(lex_single("var"), Token::Identifier("var"));
        assert_eq!(lex_single("_var"), Token::Identifier("_var"));
        assert_eq!(lex_single("var123"), Token::Identifier("var123"));
        assert_eq!(lex_single("$special"), Token::Identifier("$special"));
    }

    #[test]
    fn test_parse_string_literals() {
        assert_eq!(lex_single(r#""hello""#), Token::StringLiteral(r#""hello""#));
        assert_eq!(
            lex_single(r#""with spaces""#),
            Token::StringLiteral(r#""with spaces""#)
        );
        assert_eq!(lex_single(r#""""#), Token::StringLiteral(r#""""#));
    }

    #[test]
    fn test_parse_integer_literals() {
        assert_eq!(lex_single("42"), Token::DecIntLiteral("42"));
        assert_eq!(lex_single("0xFF"), Token::HexIntLiteral("0xFF"));
        assert_eq!(lex_single("0o77"), Token::OctIntLiteral("0o77"));
        assert_eq!(lex_single("0b1010"), Token::BinIntLiteral("0b1010"));
    }

    #[test]
    fn test_parse_real_literals() {
        assert_eq!(lex_single("3.14"), Token::RealLiteral("3.14"));
        assert_eq!(lex_single("2.5e-3"), Token::RealLiteral("2.5e-3"));
        assert_eq!(lex_single("1e10"), Token::RealLiteral("1e10"));
    }

    #[test]
    fn test_parse_comments() {
        assert_eq!(lex_single("--comment"), Token::Comment("--comment"));
        assert_eq!(
            lex_single("-- multi\nline comment"),
            Token::Comment("-- multi")
        );
    }

    fn lex_all<'s>(source: &'s str) -> Vec<Token<'s>> {
        tokenize(source).map(|t| t.unwrap()).collect()
    }

    #[test]
    fn test_parse_whitespace() {
        assert_eq!(lex_single(" "), Token::Whitespace);
        assert_eq!(lex_single("\t"), Token::Whitespace);
        assert_eq!(lex_single("\r"), Token::Whitespace);
        assert_eq!(lex_single("  "), Token::Whitespace);
        assert_eq!(lex_single("\t\t"), Token::Whitespace);
        assert_eq!(lex_single(" \t "), Token::Whitespace);
        assert_eq!(lex_single("\r\t "), Token::Whitespace);
    }

    #[test]
    fn test_parse_newlines() {
        assert_eq!(lex_single("\n"), Token::Newline);
        assert_eq!(lex_single("\n\n"), Token::Newline);
        assert_eq!(lex_single("\n\n\n"), Token::Newline);
    }

    #[test]
    fn test_whitespace_and_newlines_are_separate() {
        assert_eq!(lex_all(" \n"), vec![Token::Whitespace, Token::Newline]);
        assert_eq!(lex_all("\t\n"), vec![Token::Whitespace, Token::Newline]);
        assert_eq!(lex_all("  \n\n"), vec![Token::Whitespace, Token::Newline]);
    }

    #[test]
    fn test_empty_input() {
        assert!(tokenize("").next().is_none());
    }

    #[test]
    fn test_unrecognized_characters() {
        let mut lex = tokenize("@");
        assert!(lex.next().unwrap().is_err());
        let mut lex = tokenize("#");
        assert!(lex.next().unwrap().is_err());
        let mut lex = tokenize("`");
        assert!(lex.next().unwrap().is_err());
    }

    #[test]
    fn test_keyword_vs_identifier_prefix() {
        assert_eq!(lex_single("and"), Token::And);
        assert_eq!(lex_single("andrew"), Token::Identifier("andrew"));
        assert_eq!(lex_single("if"), Token::If);
        assert_eq!(lex_single("iffy"), Token::Identifier("iffy"));
        assert_eq!(lex_single("not"), Token::Not);
        assert_eq!(lex_single("nothing"), Token::Identifier("nothing"));
        assert_eq!(lex_single("or"), Token::Or);
        assert_eq!(lex_single("order"), Token::Identifier("order"));
        assert_eq!(lex_single("true"), Token::True);
        assert_eq!(lex_single("trueValue"), Token::Identifier("trueValue"));
        assert_eq!(lex_single("false"), Token::False);
        assert_eq!(lex_single("falseFlag"), Token::Identifier("falseFlag"));
    }

    #[test]
    fn test_multi_token_sequence() {
        assert_eq!(
            lex_all("func foo()"),
            vec![
                Token::Func,
                Token::Whitespace,
                Token::Identifier("foo"),
                Token::LParen,
                Token::RParen,
            ]
        );
        assert_eq!(
            lex_all("if x == 0\nend"),
            vec![
                Token::If,
                Token::Whitespace,
                Token::Identifier("x"),
                Token::Whitespace,
                Token::EqEq,
                Token::Whitespace,
                Token::DecIntLiteral("0"),
                Token::Newline,
                Token::End,
            ]
        );
    }

    #[test]
    fn test_bare_comment() {
        assert_eq!(lex_single("--"), Token::Comment("--"));
        assert_eq!(lex_all("--\n"), vec![Token::Comment("--"), Token::Newline]);
    }

    #[test]
    fn test_carriage_return_newline() {
        assert_eq!(lex_all("\r\n"), vec![Token::Whitespace, Token::Newline]);
        assert_eq!(
            lex_all("a\r\nb"),
            vec![
                Token::Identifier("a"),
                Token::Whitespace,
                Token::Newline,
                Token::Identifier("b"),
            ]
        );
    }
}
