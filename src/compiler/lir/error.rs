use super::super::super::build::Loc;

//for errors made by builder (eg macros)
#[derive(Debug,Clone)]
pub enum LirError {
    // LocalVarDeclPushSizeNotZero,
    // NotEnoughParamsOnStack,
    // StackSizeAlreadyZero,
    // LocalVarDeclNotInBlockOrRoot,
    ClosingFunctionNotMatching,
    ClosingBlockNotMatching,
    BlockOffsetNotFound(usize),
    BlockLabelNotFound(String,usize),
    // BlockLabelNotFound(String,usize),
    PushValuesNotZero(usize),
    // ToBlockNotFound,
    FuncParamsZeroAndVariadic,
    DeclStartNotMatching,
    // VarNotDecl,
    // AnonDeclAtRoot,
    DuplicateFuncParam(usize,String),
}

impl std::fmt::Display for LirError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f,"{:?}",self)
    }
}

impl std::error::Error for LirError {
    fn description(&self) -> &str {
        "scriptlang lir error"
    }
}


#[derive(Debug,Clone)]
pub enum LirCompileErrorType {
    VarNotDecl(String),
    LabelDupl(String),
    LabelNotFound(String),
    SymbolLimitReached, //google says so
    LimitExceeded(&'static str), //google says so
    InvalidIncludePath(String), //google says so
    PushValuesNotZero(usize),
    LocLimitReached,
    GotoStackMismatch { from: usize, to: usize },
    GotoStackUnderflow { min_pushed: usize, label_pushed: usize },
    GotoCrossBlockWithStack { pushed: usize },
    BlockToWithStack { pushed: usize },

    NotEnoughParamsOnStack { required: usize, actual: usize },
    StackSizeAlreadyZero,
}


//compile errors, need better name
#[derive(Debug,Clone)]
pub struct LirCompileError {
    pub loc:Loc,
    pub error_type:LirCompileErrorType,

}



impl std::fmt::Display for LirCompileError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f,"{:?}",self)
    }
}

impl std::error::Error for LirCompileError {
    fn description(&self) -> &str {
        "scriptlang lir var error"
    }
}
