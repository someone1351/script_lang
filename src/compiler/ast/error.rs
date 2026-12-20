
use crate::compiler::lir::error::LirError;
use crate::Loc;

#[derive(Debug, Clone)]
pub enum AstErrorType {
    Lir(LirError),
    InvalidSetTarget,
    ContinueNotInLoop,
    BreakNotInLoop,
    ReturnNotInFunc,
}

#[derive(Debug, Clone)]
pub struct AstError {
    pub loc: Loc,
    pub error_type: AstErrorType,
}

impl AstError {
    pub fn new(loc: Loc, error_type: AstErrorType) -> Self {
        Self { loc, error_type }
    }

    pub fn from_lir(loc: Loc, err: LirError) -> Self {
        Self {
            loc,
            error_type: AstErrorType::Lir(err),
        }
    }
}
