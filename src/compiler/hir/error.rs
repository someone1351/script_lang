use std::num::ParseIntError;

use crate::ast::error::AstError;
use crate::Loc;

#[derive(Debug, Clone)]
pub struct FormatError {
    pub loc: Loc,
    pub error_type: FormatErrorType,
}

impl FormatError {
    pub fn new(loc: Loc, error_type: FormatErrorType) -> Self {
        Self { loc, error_type }
    }
}

#[derive(Debug,Clone)]
pub enum  FormatErrorType {
    Unexpected,
    ClosingBracket,
    ClosingBrace,
    NoIndex,
    NoField,
    // NoVariable,
    Int(ParseIntError),
}


#[derive(Debug, Clone)]
pub enum HirErrorType {
    Ast(AstError),
    InvalidSetTarget,
    ContinueNotInLoop,
    BreakNotInLoop,
    ReturnNotInFunc,
}

#[derive(Debug, Clone)]
pub struct HirError {
    pub loc: Loc,
    pub error_type: HirErrorType,
}

impl HirError {
    pub fn new(loc: Loc, error_type: HirErrorType) -> Self {
        Self { loc, error_type }
    }

    pub fn from_ast(loc: Loc, err: AstError) -> Self {
        Self {
            loc,
            error_type: HirErrorType::Ast(err),
        }
    }
}
