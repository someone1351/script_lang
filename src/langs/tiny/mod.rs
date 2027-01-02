mod error;
mod parser;
mod tokeniser;
mod lexer;

pub use error::{CompileError, CompileErrorType};

use std::path::Path;
use crate::build::BuildVal;
use crate::compiler::lir::Lir;

use crate::compiler::hir;
// use crate::primitive_types::StringVal;



pub fn compile<'p, 't>(
    src: &'t str,
    version: usize,
    path: Option<&'p Path>,
    keep_src: bool,
) -> Result<BuildVal, CompileError<'p, 't>> {
    let tokens = tokeniser::tokenise(src, path)?;
    let ast_exprs = parser::parse_root(&tokens, src, path)?;

    let mut hir_exprs = hir::lower_ast_to_hir(&ast_exprs).map_err(|e| CompileError {
        src: Some(src),path,loc: e.loc,error_type: CompileErrorType::Hir(e.error_type),
    })?;

    hir::fold_constants(&mut hir_exprs);

    let mut lir = Lir::new();
    hir::lower_hir_to_lir(&mut hir_exprs, &mut lir).map_err(|e| CompileError {
        src: Some(src),path,loc: e.loc,error_type: CompileErrorType::Hir(e.error_type),
    })?;

    // lower_to_lir(&ast_exprs, &mut lir).map_err(|e| CompileError {
    //     src: Some(src),
    //     path,
    //     loc: e.loc,
    //     error_type: CompileErrorType::Ast(e),
    // })?;

    // let kept_src = keep_src.then(|| StringVal::new(src));
    let kept_src = keep_src.then(|| src.into());
    let build = lir.compile(version, path, kept_src).map_err(|e| CompileError {
        src: Some(src),
        path,
        loc: e.loc,
        error_type: CompileErrorType::Lir(e),
    })?;

    Ok(BuildVal::new(build))
}
