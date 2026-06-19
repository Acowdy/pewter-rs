use logos::Logos;

// TODO: proper error handling during lexing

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

    #[regex(r"[_a-zA-Z][_a-zA-Z0-9]*")]
    Identifier,
    #[regex(r#""[^\n"]*""#)]
    StringLiteral,
    #[regex(r"[0-9]+")]
    DecIntLiteral,
    #[regex(r"0[xX][0-9a-fA-F]+")]
    HexIntLiteral,
    #[regex(r"0[oO][0-7]+")]
    OctIntLiteral,
    #[regex(r"0[bB][01]+")]
    BinIntLiteral,
    #[regex(r"[0-9]+(\.[0-9]+)?([eE][-+]?[0-9]+)?", priority = 3)]
    RealLiteral,

    #[regex("--[^\n]*", allow_greedy = true)]
    Comment,
    #[regex("[ \t\n\r]+")]
    Whitespace,
}
