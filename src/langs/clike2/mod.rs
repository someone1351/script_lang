
pub mod error;
pub mod format;
pub mod char_input;
pub mod tokeniser2;
pub mod parser;
pub mod format_error;

use crate::compiler::hir;
use crate::compiler::lir::Lir;
use crate::langs::clike2::tokeniser2::{tokenise2, Token};
// use crate::primitive_types::StringVal;
use crate::BuildVal;
use std::path::Path;

pub use error::*;

// use super::super::builder::*;

// use cmds::*;

// pub type CExprBuilder<'a>=Builder<'a,PrimitiveIterContainer<'a>,BuilderErrorType>;
// type CExprBuilderTaken<'a>=BuilderTaken<'a,PrimitiveIterContainer<'a>,BuilderErrorType>;

// pub type Cmd = for<'a> fn(&mut PrimitiveIterContainer<'a>, &mut CExprBuilder<'a>) -> Result<(),BuilderError<BuilderErrorType>>;


pub fn compile<'t,'p>(src:&'t str,path:Option<&'p Path>,) -> Result<BuildVal,CompileError<'p, 't>> {
    let tokens: Vec<Token<'t>> = tokenise2(src, path)?;

    let mut parser = parser::Parser::new(&tokens, Some(src), path);
    let ast_exprs= parser.parse_program()?;

    // ast::lower_to_lir(&ast, &mut lir).map_err(|e|CompileError{
    //     src: Some(src), path, loc: e.loc, error_type:CompileErrorType::Ast(e.error_type)
    // })?;
    let mut hir_exprs = hir::lower_ast_to_hir(&ast_exprs).map_err(|e| CompileError {
        src: Some(src),path,loc: e.loc,error_type: CompileErrorType::Hir(e.error_type),
    })?;

    hir::fold_constants(&mut hir_exprs);

    let mut lir = Lir::new();
    hir::lower_hir_to_lir(&mut hir_exprs, &mut lir).map_err(|e| CompileError {
        src: Some(src),path,loc: e.loc,error_type: CompileErrorType::Hir(e.error_type),
    })?;

    let build=lir.compile(0, path, Some(src.into()), ).map_err(|e|CompileError{
        src:Some(src), path, loc: e.loc, error_type: CompileErrorType::LirCompile(e.error_type),
    })?;

    Ok(BuildVal::new(build))
}

