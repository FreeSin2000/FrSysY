use crate::ast::*;
use crate::error::*;
use crate::token::*;

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }
    fn error(&self, token: &Token, msg: impl Into<String>) -> CompileError {
        CompileError::new(ErrorType::ParseError, token.line, token.col, msg)
    }
    pub fn parse(&mut self) -> Result<CompUnit, CompileError> {
        self.comp_unit()
    }

    fn comp_unit(&mut self) -> Result<CompUnit, CompileError> {
        Ok(CompUnit::FuncDef(self.func_def()?))
    }

    fn func_def(&mut self) -> Result<FuncDef, CompileError> {
        let func_type = self.func_type()?;
        let ident = self.consume(TokenType::Ident, "Expect identifier")?;
        self.consume(TokenType::LeftParen, "Expect '{' after function name")?;
        self.consume(TokenType::RightParen, "Expect '}' after function args")?;
        let block = self.block()?;
        Ok(FuncDef {
            func_type,
            ident,
            block,
        })
    }

    fn func_type(&mut self) -> Result<FuncType, CompileError> {
        self.consume(TokenType::Int, "Expect 'int' keyword")?;
        Ok(FuncType::Int)
    }

    fn block(&mut self) -> Result<Block, CompileError> {
        self.consume(TokenType::LeftBrace, "Expect '{' before block")?;
        let stmt = self.stmt()?;
        self.consume(TokenType::RightBrace, "Expect '}' after block")?;
        Ok(Block { stmt })
    }

    fn stmt(&mut self) -> Result<Stmt, CompileError> {
        self.consume(TokenType::Return, "Expect return statement")?;
        let stmt = Stmt::Number(self.number()?);
        self.consume(TokenType::Semicolon, "Expect ';' after statment.")?;
        Ok(stmt)
    }

    fn number(&mut self) -> Result<Number, CompileError> {
        let token = self.consume(TokenType::IntNum, "Expect a int number")?;
        let num = match token.literal_val {
            Some(literal_val) => match literal_val {
                LiteralValue::IntNum(num) => num,
                // _ => {
                //     return Err(CompileError::new(
                //         ErrorType::ParseError,
                //         token.line,
                //         token.col,
                //         "Expect an Integer",
                //     ));
                // }
            },
            _ => {
                return Err(CompileError::new(
                    ErrorType::ParseError,
                    token.line,
                    token.col,
                    "Expect a Number",
                ));
            }
        };
        Ok(Number::IntConst(num))
    }

    fn consume(&mut self, token_type: TokenType, msg: &str) -> Result<Token, CompileError> {
        let token = self.peek();
        if token_type == token.ty() {
            Ok(self.advance())
        } else {
            Err(self.error(&token, format!("{}, find {}", msg, token.lexme)))
        }
    }

    fn peek(&self) -> Token {
        assert!(!self.is_at_end());
        let token = self.tokens[self.current].clone();
        token
    }

    fn advance(&mut self) -> Token {
        assert!(!self.is_at_end());
        let token = self.tokens[self.current].clone();
        self.current = self.current + 1;
        token
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.tokens.len()
    }
}
