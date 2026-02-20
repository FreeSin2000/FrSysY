use crate::error::*;
use crate::token::{
    LiteralValue, Token,
    TokenType::{self, *},
};

pub struct Scanner<'a> {
    src: &'a str,
    start: usize,
    current: usize,
    line: usize,
    col: usize,
    send_eof: bool,
}

impl<'a> Iterator for Scanner<'a> {
    type Item = Result<Token, CompileError>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.send_eof {
            None
        } else {
            Some(self.scan_token())
        }
    }
}

impl<'a> Scanner<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            src: src,
            start: 0,
            current: 0,
            line: 1,
            col: 1,
            send_eof: false,
        }
    }

    fn error(&self, msg: impl Into<String>) -> CompileError {
        CompileError::new(ErrorType::LexicalError, self.line, self.col, msg)
    }

    fn str_to_int(s: &str) -> Result<i32, CompileError> {
        let mut radix = 10;
        let mut input = s;
        if s.starts_with("0x") || s.starts_with("0X") {
            radix = 16;
            input = &s[2..];
        } else if s.starts_with('0') && s.len() > 1 {
            println!("Find an Oct");
            radix = 8;
            input = &s[1..];
        }
        let mut result: i32 = 0;
        for c in input.chars() {
            let digit = c.to_digit(radix).expect("Invalid char.") as i32;
            result = result * (radix as i32) + digit;
        }
        Ok(result)
    }
    fn make_token(&self, token_type: TokenType) -> Result<Token, CompileError> {
        let start = self.start;
        let end = self.current;
        let line = self.line;
        let col = self.col;
        let lexme = String::from(&self.src[self.start..self.current]);
        let literal_val = match token_type {
            IntNum => match Self::str_to_int(&lexme) {
                Ok(num) => Some(LiteralValue::IntNum(num)),
                Err(e) => return Err(e),
            },
            _ => None,
        };
        Ok(Token::new(
            token_type,
            start,
            end,
            line,
            col,
            lexme,
            literal_val,
        ))
    }
    fn skip_whitespaces(&mut self) {
        loop {
            match self.peek() {
                ' ' | '\t' | '\r' => {
                    self.advance();
                    self.col = self.col + 1;
                }
                '\n' => {
                    self.line = self.line + 1;
                    self.col = 1;
                    self.advance();
                }
                '/' => {
                    if self.peek_next() == '/' {
                        while self.peek() != '\n' && !self.is_at_end() {
                            self.advance();
                        }
                    } else {
                        if self.peek_next() == '*' {
                            self.advance();
                            self.advance();
                            let mut comment_depth = 1;
                            while comment_depth > 0 && !self.is_at_end() {
                                if self.peek() == '*' && self.peek_next() == '/' {
                                    self.advance();
                                    self.advance();
                                    comment_depth -= 1;
                                    if comment_depth == 0 {
                                        break;
                                    }
                                } else if self.peek() == '/' && self.peek_next() == '*' {
                                    self.advance();
                                    self.advance();
                                    comment_depth += 1;
                                } else {
                                    if self.advance() == '\n' {
                                        self.line += 1;
                                    }
                                }
                            }
                        }
                    }
                }
                _ => {
                    break;
                }
            }
        }
        self.start = self.current;
    }
    fn scan_token(&mut self) -> Result<Token, CompileError> {
        self.skip_whitespaces();
        let token = match self.advance() {
            '\0' => {
                self.send_eof = true;
                self.make_token(EOF)
            }
            '(' => self.make_token(LeftParen),
            ')' => self.make_token(RightParen),
            '{' => self.make_token(LeftBrace),
            '}' => self.make_token(RightBrace),
            ';' => self.make_token(Semicolon),
            c => {
                if c.is_ascii_digit() {
                    if self.peek() == 'x' || self.peek() == 'X' {
                        self.advance();
                    }
                    self.int_num()
                } else if c.is_ascii_alphabetic() {
                    self.identifier()
                } else {
                    Err(self.error("Unrecognized Token."))
                }
            }
        };
        self.col = self.col + (self.current - self.start);
        self.start = self.current;
        token
    }

    fn int_num(&mut self) -> Result<Token, CompileError> {
        while self.peek().is_ascii_hexdigit() {
            self.advance();
        }

        self.make_token(IntNum)
    }

    fn identifier(&mut self) -> Result<Token, CompileError> {
        while self.peek().is_ascii_alphanumeric() {
            self.advance();
        }

        let token_type = match &self.src[self.start..self.current] {
            "int" => Int,
            "return" => Return,
            _ => Ident,
        };

        self.make_token(token_type)
    }

    fn peek(&self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            let chars = self.src.as_bytes();
            chars[self.current] as char
        }
    }

    fn peek_next(&self) -> char {
        if self.current + 1 >= self.src.len() {
            '\0'
        } else {
            let chars = self.src.as_bytes();
            chars[self.current + 1] as char
        }
    }

    fn advance(&mut self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            let chars = self.src.as_bytes();
            let c = chars[self.current] as char;
            self.current = self.current + 1;
            c
        }
    }

    fn is_at_end(&self) -> bool {
        return self.current >= self.src.len();
    }
}
