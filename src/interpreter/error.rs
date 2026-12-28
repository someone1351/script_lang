use std::num::{ParseFloatError, ParseIntError, TryFromIntError};
use std::path::PathBuf;
use std::sync::Arc;


// use crate::interpreter::custom::CustomError;
use crate::{custom_type::*, CoreType, };

use super::super::build::*;
use super::machine::*;


#[derive(Debug,Eq,PartialEq)]
pub enum MachineErrorType{
    JmpErr(usize), //instr_pos,
    JmpUpErr(usize), //instr_offset_ind,
    JmpDownErr(usize), //instr_offset_ind,
    InvalidStackAccess(usize), //stack_offset
    // CannotSetStackParam(usize), //param_ind
    // InvalidStackPop(usize), //
    // StackPop,
    MissingSymbol(usize), //symbol_ind
    ConstNotFound(String),
    // GlobalNotAFunc(String),
    // LocalNotAFunc,
    ValueNotAFunc(String),
    ConstOrMethodNotFound(String,Vec<String>),
    // BoundFuncNotFound(String),
    MethodNotFound(String,Vec<String>),
    FieldNotFound(String,Vec<String>),
    // MethodOrGlobalVarNotFound(String),
    MethodRunError(String), //msg //Option<String>, Option<Vec<String>>,
    // InvalidFunctionParamsNum(usize), //req params num
    IncludeResolveError(Arc<PathBuf>),
    CircularInclude(Arc<PathBuf>),

    // // CustomDataBorrowError,
    // CustomDataBorrowMutError,
    // // CustomInstanceEmpty,
    // // CustomIdEmpty,
    // // CustomOwnerIdEmpty,
    // CustomDataDead,
    // CustomDataEmpty,
    // CustomDataNotMut,
    // CustomDataNotNonMut,
    // CustomDataInvalidCast{given_type:String,expecting_type:String,},


    Custom(CustomError),

    FuncBorrowMutError,
    GetUndefinedVar,
    SetUndefinedVar,

    VoidNotExpr, //necessary?
    StackLimitReached(usize),

    IntInto,
    FloatInto,

    CannotCallBuildFuncFromBoundFunc(String),
    FuncReturnedUndefined(Option<String>),
    MethodReturnedUndefined(String),

    // CannotCallMutBoundFuncFromBoundFunc(String),


}

impl From<MachineErrorType> for MachineError {
    fn from(value: MachineErrorType) -> Self {
        MachineError::new(value)
    }
}
impl From<CustomError> for MachineErrorType {
    fn from(value: CustomError) -> Self {
        MachineErrorType::Custom(value)
    }
}

impl From<CustomError> for MachineError {
    fn from(value: CustomError) -> Self {
        MachineError::new(MachineErrorType::Custom(value))
    }
}

impl From<TryFromIntError> for MachineError {
    fn from(_value: TryFromIntError) -> Self {
        MachineError::new(MachineErrorType::IntInto)
    }
}
impl From<ParseIntError> for MachineError {
    fn from(_: ParseIntError) -> Self {
        MachineError::new(MachineErrorType::IntInto)
    }
}

impl From<ParseFloatError> for MachineError {
    fn from(_: ParseFloatError) -> Self {
        MachineError::new(MachineErrorType::FloatInto)
    }
}

#[derive(Debug)]
pub struct MachineError{
    // pub path : Option<PathBuf>,
    pub build : Option<BuildT>,
    pub loc : Option<Loc>,
    pub error_type : MachineErrorType,
}

impl MachineError{
    pub fn from_machine<C:CoreType>(machine:&Machine<C>, error_type : MachineErrorType) -> Self {
        Self{
            build : machine.cur_build(),
            // loc : machine.cur_build().and_then(|cur_build|cur_build.instr_locs.get(&(machine.instr_pos() as InstrPos)).cloned()),
            loc: machine.cur_build().and_then(|b| b.instr_loc(machine.instr_pos())),
            error_type,
        }
    }

    //google says so
    pub fn with_machine<C: CoreType>(self, machine: &Machine<C>) -> Self {
        if self.build.is_none() {
            Self::from_machine(machine, self.error_type)
        } else {
            self
        }
    }
    // pub fn param_new<S: Into<String>>(machine:&Machine, param_ind:usize,msg : S) -> Self {
    //     let msg=msg.into();
    //     let error_type=MachineErrorType::MethodRunError(msg);

    //     Self{
    //         build : machine.cur_build(),
    //         loc : machine.cur_build().and_then(|cur_build|cur_build.instr_locs.get(&machine.instr_pos()).cloned()),
    //         error_type,
    //     }
    // }

    pub fn method<S: Into<String>>(msg : S) -> Self {
        Self { build : None, loc : None, error_type:MachineErrorType::MethodRunError(msg.into()), }
    }

    pub fn new(error_type : MachineErrorType) -> Self {
        // if error_type==MachineErrorType::CustomDataInvalidCast {
        //     // panic!("");

        // }
        Self{
            // path : machine.cur_build().path.clone(),
            build : None,
            loc : None,
            error_type,
        }
    }

    // pub fn bound_func_new<S: Into<String>>(msg:S) -> Self {
    //     // panic!("");
    //     Self::new(MachineErrorType::BoundFuncError(msg.into()))

    // }

    pub fn eprint(&self, msg : Option<String>) {
        // let path = self.build.as_ref().and_then(|b|b.path.clone());
        // let path = path.as_ref().map(|p|p.as_path());

        // let src=self.build.clone().and_then(|b|b.src.clone());
        // let src=src.as_ref().map(|s|s.as_str());

        // eprint_error(&self.error_type,path,self.loc,src,msg);
        // let src=self.build.as_ref().and_then(|b|b.src.as_ref()).map(|s|s.as_str());



        eprintln!("{}{}",
            msg.map(|x|format!("{x}: ")).unwrap_or_default(),
            error_msg(
                &self.error_type,
                self.loc.unwrap_or(Loc::zero()),
                self.build.as_ref().and_then(|b|b.src.as_ref()).map(|s|s.as_str()),
                self.build.as_ref().and_then(|b|b.path()),
            ),
        );

    }
}

impl std::fmt::Display for MachineError{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        // write!(f,"At {} : {:?}",self.loc, self.error_type)
        // write!(f,"At {:?}",self.error_type)
        write!(f,"{}",error_msg(&self.error_type,self.loc.unwrap_or(Loc::zero()),None,self.build.as_ref().and_then(|b|b.path())))
    }
}

impl std::error::Error for MachineError{
    fn description(&self) -> &str {
        "Machine Error"
    }
}
