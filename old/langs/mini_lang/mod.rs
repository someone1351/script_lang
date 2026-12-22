mod codegen;
mod error;
mod lexer;
mod parser;

pub use error::{CompileError, CompileErrorType, MiniErrorType};

use std::path::Path;
use crate::build::BuildT;
use crate::compiler::ast::Ast;
use crate::compiler::builder::Builder;
use crate::primitive_types::StringVal;
use codegen::{compile_atom, compile_block, compile_stmt, MiniBuilder, Node};

pub struct Compiler;

impl Compiler {
    pub fn new() -> Self {
        Self
    }

    pub fn compile<'p, 't>(
        &self,
        src: &'t str,
        version: usize,
        path: Option<&'p Path>,
        keep_src: bool,
    ) -> Result<BuildT, CompileError<'p, 't>> {
        let toks = lexer::lex(src, path)?;
        let mut pos = 0;
        let stmts = parser::parse_block(&toks, &mut pos, false, src, path)?;

        let mut builder: MiniBuilder = Builder::new();
        for stmt in &stmts {
            compile_stmt(&mut builder, stmt).map_err(|e| CompileError {
                src: Some(src),
                path,
                loc: e.loc,
                error_type: CompileErrorType::Builder(e.error_type),
            })?;
        }
        builder.end_stack_check();

        let mut ast = Ast::new();
        builder
            .generate_ast(&mut ast, |b, node| match node {
                Node::EvalAtom(atom) => compile_atom(b, atom),
                Node::EvalBlock(block, loc) => compile_block(b, block, loc),
            })
            .map_err(|e| CompileError {
                src: Some(src),
                path,
                loc: e.loc,
                error_type: CompileErrorType::Builder(e.error_type),
            })?;

        let kept_src = keep_src.then(|| StringVal::new(src));
        let build = ast
            .compile(version, path, kept_src, keep_src, keep_src)
            .map_err(|e| CompileError {
                src: Some(src),
                path,
                loc: e.loc,
                error_type: CompileErrorType::Ast(e.error_type),
            })?;

        Ok(BuildT::new(build))
    }
}
