use crate::{
    ast::Module,
    error::CompileError,
    lexer::Lexer,
    parser::Parser,
    typechecker::TypeChecker,
};
use std::path::PathBuf;

pub struct Session {
    pub path: PathBuf,
    pub source: String,
}

impl Session {
    pub fn new(path: PathBuf, source: String) -> Self {
        Self { path, source }
    }

    pub fn compile(&mut self) -> Result<Vec<u8>, CompileError> {
        // 1. Lex
        let lexer = Lexer::new(&self.source);
        let tokens = lexer.tokenize()?;

        // 2. Parse
        let mut parser = Parser::new(tokens, &self.source);
        let ast = parser.parse_module()?;

        // 3. Type-check
        let mut checker = TypeChecker::new();
        let typed = checker.check_module(ast)?;

        // 4. Codegen (stub — emits placeholder bytes)
        Ok(format!("{typed:#?}").into_bytes())
    }
}
