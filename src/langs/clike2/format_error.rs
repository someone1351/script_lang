use std::num::ParseIntError;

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
