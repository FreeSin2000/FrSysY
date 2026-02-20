#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenType {
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,
    Question,
    Colon,
    Return,

    Int,

    Ident,
    IntNum,

    EOF,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    start: usize,
    end: usize,
}


impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LiteralValue {
    IntNum(i32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub token_type: TokenType,
    pub span: Span,
    pub line: usize,
    pub col: usize,
    pub lexme: String,
    pub literal_val: Option<LiteralValue>,
}

impl Token {
    pub fn new(token_type: TokenType, start: usize, end: usize, line: usize, col: usize, lexme: String, literal_val: Option<LiteralValue>) -> Self {
        Token {
            token_type,
            span: Span::new(start, end),
            line, 
            col,
            lexme,
            literal_val,
        }
    }
    pub fn ty(&self) -> TokenType {
        self.token_type
    }
}
