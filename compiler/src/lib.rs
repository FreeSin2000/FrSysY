pub mod token;
pub mod ast;
pub mod error;

mod scanner;
mod parser;
mod ir_generator;

pub use scanner::Scanner;
pub use parser::*;

use crate::{error::CompileError, ir_generator:: KoopaTranslator};
use std::fs;


pub enum ConfigMode {
    Koopa,
    Riscv,
}
pub struct Config {
    pub mode: ConfigMode,
    pub input_path: String,
    pub output_path: String,
}

impl Config {
    pub fn new(args: &[String]) -> Self {
        let config_mode = args[1].clone();
        let input_path = args[2].clone();
        let output_path = args[4].clone();
        let mode = match config_mode.as_str() {
            "-koopa" => ConfigMode::Koopa,
            "-riscv" => ConfigMode::Riscv,
            _ => todo!("Unexpected mode."),
        };
        Config { 
            mode,
            input_path,
            output_path,
        }
    }
}

pub struct MySysY {
    src: String,
}

impl MySysY {
    pub fn new(src: String) -> Self {
        MySysY {
            src,
        }
    }

    pub fn run(&mut self, config: Config) -> Result<(), CompileError>{
        let scanner = Scanner::new(&self.src);
        let mut tokens = vec![];
        for token in scanner {
            match token {
                Ok(t) => tokens.push(t),
                Err(e) => {
                    self.report(&e);
                    return Err(e);
                },
            }
        };
        let mut parser =  Parser::new(tokens);
        let mut koopa_translator = KoopaTranslator{};

        match parser.parse() {
            Ok(comp_unit) => {
                println!("{:#?}", comp_unit);
                let ir_text = koopa_translator.gen_koopa_text(&comp_unit);
                match config.mode {
                    ConfigMode::Koopa => {
                        let _ = fs::write(config.output_path, ir_text);
                    },
                    ConfigMode::Riscv => todo!("Unimplement riscv asm gen."),
                };
                // println!("{}", ir_text);
            },
            Err(e) => {
                self.report(&e);
                return Err(e);
            },
        }
        Ok(())
    }

    fn report(&self, e: &CompileError) {
        eprintln!("{}", e);
    }
}