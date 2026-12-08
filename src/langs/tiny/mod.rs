mod codegen;
mod error;
mod parser;
mod scanner;

pub use error::{CompileError, CompileErrorType};

use std::path::Path;
use crate::build::BuildT;
use crate::compiler::ast::Ast;
use crate::compiler::builder::Builder;
use crate::primitive_types::StringVal;
use codegen::{compile_expr, MiniBuilder, Node};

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
        let exprs = parser::parse_root(src, path)?;

        let mut builder: MiniBuilder = Builder::new();
        for expr in &exprs {
            compile_expr(&mut builder, expr).map_err(|e| CompileError {
                src: Some(src),
                path,
                loc: e.loc,
                error_type: CompileErrorType::Builder(e),
            })?;
        }
        // builder.end_stack_check();

        let mut ast = Ast::new();
        builder
            .generate_ast(&mut ast, |b, Node::Eval(expr)| compile_expr(b, expr))
            .map_err(|e| CompileError {
                src: Some(src),
                path,
                loc: e.loc,
                error_type: CompileErrorType::Builder(e),
            })?;

        let kept_src = keep_src.then(|| StringVal::new(src));
        let build = ast
            .compile(version, path, kept_src, keep_src, keep_src)
            .map_err(|e| CompileError {
                src: Some(src),
                path,
                loc: e.loc,
                error_type: CompileErrorType::Ast(e),
            })?;

        Ok(BuildT::new(build))
    }
}
