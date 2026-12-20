use crate::compiler::lir::error::LirError;
use crate::Loc;

#[derive(Debug, Clone)]
pub enum HirErrorType {
    Lir(LirError),
    InvalidSetTarget,
    ContinueNotInLoop,
    BreakNotInLoop,
    ReturnNotInFunc,
    VarNotDecl(String),
    LabelDupl(String),
    LabelNotFound(String),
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

    pub fn from_lir(loc: Loc, err: LirError) -> Self {
        Self {
            loc,
            error_type: HirErrorType::Lir(err),
        }
    }
}
