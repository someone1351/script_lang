
pub mod error;
pub mod format;
pub mod char_input;
pub mod tokeniser2;
pub mod parser;
pub mod format_error;

use crate::ast::Ast;
use crate::clike2::tokeniser2::{tokenise2, Token};
use crate::compiler::hir;
use crate::primitive_types::StringVal;
use crate::BuildT;
use std::path::Path;

pub use error::*;

// use super::super::builder::*;

// use cmds::*;

// pub type CExprBuilder<'a>=Builder<'a,PrimitiveIterContainer<'a>,BuilderErrorType>;
// type CExprBuilderTaken<'a>=BuilderTaken<'a,PrimitiveIterContainer<'a>,BuilderErrorType>;

// pub type Cmd = for<'a> fn(&mut PrimitiveIterContainer<'a>, &mut CExprBuilder<'a>) -> Result<(),BuilderError<BuilderErrorType>>;


pub fn compile<'t,'p>(src:&'t str,path:Option<&'p Path>,) -> Result<BuildT,CompileError<'p, 't>> {
    let tokens: Vec<Token<'t>> = tokenise2(src, path)?;

    let mut ast = Ast::new();
    let mut parser = parser::Parser::new(&tokens, Some(src), path);
    let hir= parser.parse_program()?;

    hir::lower_to_ast(&hir, &mut ast).map_err(|e|CompileError{
        src: Some(src), path, loc: e.loc, error_type:CompileErrorType::Hir(e.error_type)
    })?;

    let build=ast.compile(0, path, Some(StringVal::new(src)), true, true).map_err(|e|CompileError{
        src:Some(src), path, loc: e.loc, error_type: CompileErrorType::AstCompile(e.error_type),
    })?;

    Ok(BuildT::new(build))
}

