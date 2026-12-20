mod error;
mod parser;
mod tokeniser;

pub use error::{CompileError, CompileErrorType};

use std::path::Path;
use crate::build::BuildT;
use crate::compiler::lir::Ast;
use crate::compiler::hir::lower_to_ast;
use crate::primitive_types::StringVal;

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
        let tokens = tokeniser::tokenise(src, path)?;
        let hir_exprs = parser::parse_root(&tokens, src, path)?;

        let mut ast = Ast::new();
        lower_to_ast(&hir_exprs, &mut ast).map_err(|e| CompileError {
            src: Some(src),
            path,
            loc: e.loc,
            error_type: CompileErrorType::Hir(e),
        })?;

        let kept_src = keep_src.then(|| StringVal::new(src));
        let build = ast.compile(version, path, kept_src).map_err(|e| CompileError {
            src: Some(src),
            path,
            loc: e.loc,
            error_type: CompileErrorType::Ast(e),
        })?;

        Ok(BuildT::new(build))
    }
}
