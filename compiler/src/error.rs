#[derive(Clone, Copy, Debug)]
pub enum ErrorType {
    LexicalError,
    ParseError,
}
#[derive(Clone, Debug)]
pub struct CompileError {
    error_type: ErrorType,
    line: usize,
    col: usize,
    message: String,
}

use std::fmt;

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let prefix = match self.error_type {
            ErrorType::LexicalError => "Lexical Error",
            ErrorType::ParseError => "Parse Error",
        };
        write!(f, "[{} at Line {}, Column {}] {}", prefix, self.line, self.col, self.message)
    }
}

impl CompileError {
    pub fn new(ty: ErrorType, line: usize, col: usize, msg: impl Into<String>) -> Self {
        Self {
            error_type: ty,
            line,
            col, 
            message: msg.into(),
        }
    }
}

