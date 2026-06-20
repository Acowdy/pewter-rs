use logos::{Lexer, Logos};

// TODO: proper error handling during lexing
// TODO: Track position of tokens in file with Logos extras

#[derive(Logos, Debug, Copy, Clone, PartialEq, Eq)]
pub enum Token {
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
    #[token("while")]
    While,

    #[regex(r"\$?[_a-zA-Z][_a-zA-Z0-9]*")]
    Identifier,
    // #[regex(r#""[^\n"]*""#)]
    // StringLiteral,
    #[regex(r"0|[1-9][0-9]*")]
    DecIntLiteral,
    #[regex(r"0[xX][0-9a-fA-F]+")]
    HexIntLiteral,
    #[regex(r"0[oO][0-7]+")]
    OctIntLiteral,
    #[regex(r"0[bB][01]+")]
    BinIntLiteral,
    // #[regex(r"(0|[1-9][0-9]*)(\.[0-9]+)?([eE][-+]?[0-9]+)?", priority = 1)]
    // RealLiteral,
    #[regex("--[^\n]*", allow_greedy = true)]
    Comment,
    #[regex("[ \t\r]+")]
    Whitespace,
    #[regex("\n+")]
    Newline,
}

pub fn tokenize<'s>(source: &'s str) -> Lexer<'s, Token> {
    Token::lexer(source)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex_single(source: &str) -> Token {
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
        assert_eq!(lex_single("while"), Token::While);
    }

    #[test]
    fn test_parse_identifiers() {
        assert_eq!(lex_single("var"), Token::Identifier);
        assert_eq!(lex_single("_var"), Token::Identifier);
        assert_eq!(lex_single("var123"), Token::Identifier);
        assert_eq!(lex_single("$special"), Token::Identifier);
    }

    // #[test]
    // fn test_parse_string_literals() {
    //     assert_eq!(lex_single("\"hello\""), Token::StringLiteral);
    //     assert_eq!(lex_single("\"with spaces\""), Token::StringLiteral);
    //     assert_eq!(lex_single("\"\""), Token::StringLiteral);
    // }

    #[test]
    fn test_parse_integer_literals() {
        assert_eq!(lex_single("42"), Token::DecIntLiteral);
        assert_eq!(lex_single("0xFF"), Token::HexIntLiteral);
        assert_eq!(lex_single("0o77"), Token::OctIntLiteral);
        assert_eq!(lex_single("0b1010"), Token::BinIntLiteral);
    }

    // #[test]
    // fn test_parse_real_literals() {
    //     assert_eq!(lex_single("3.14"), Token::RealLiteral);
    //     assert_eq!(lex_single("2.5e-3"), Token::RealLiteral);
    //     assert_eq!(lex_single("1e10"), Token::RealLiteral);
    // }

    #[test]
    fn test_parse_comments() {
        assert_eq!(lex_single("--comment"), Token::Comment);
        assert_eq!(lex_single("-- multi\nline comment"), Token::Comment);
    }
}
