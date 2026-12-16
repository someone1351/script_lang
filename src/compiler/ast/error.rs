use super::super::super::build::Loc;

//for errors made by builder (eg macros)
#[derive(Debug,Clone)]
pub enum AstError {
    // LocalVarDeclPushSizeNotZero,
    NotEnoughParamsOnStack,
    StackSizeAlreadyZero,
    // LocalVarDeclNotInBlockOrRoot,
    ClosingFunctionNotMatching,
    ClosingBlockNotMatching,
    BlockOffsetNotFound(usize),
    // BlockLabelNotFound(String,usize),
    PushValuesNotZero(usize),
    // ToBlockNotFound,
    FuncParamsZeroAndVariadic,
    DeclStartNotMatching,
    // VarNotDecl,
    // AnonDeclAtRoot,
    DuplicateFuncParam(usize,String),
}

impl std::fmt::Display for AstError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f,"{:?}",self)
    }
}

impl std::error::Error for AstError {
    fn description(&self) -> &str {
        "scriptlang ast error"
    }
}


#[derive(Debug,Clone)]
pub enum AstCompileErrorType {
    VarNotDecl(String),
    LabelDupl(String),
    LabelNotFound(String),
    SymbolLimitReached, //google says so
    LimitExceeded(&'static str), //google says so
    InvalidIncludePath(String), //google says so
    PushValuesNotZero(usize),
    LocLimitReached,
}


//compile errors, need better name
#[derive(Debug,Clone)]
pub struct AstCompileError {
    pub loc:Loc,
    pub error_type:AstCompileErrorType,

}



impl std::fmt::Display for AstCompileError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f,"{:?}",self)
    }
}

impl std::error::Error for AstCompileError {
    fn description(&self) -> &str {
        "scriptlang ast var error"
    }
}
