
// use std::{any::Any, sync::Arc};

use std::{path::PathBuf, sync::Arc};

/*
can't allow params to be set,
    if not all params provided, then there is no where to set
    and if allowed the params provided to be set, then can't
      rely on being able to set the param
      unless provided space on heap instead?
    should make it an error in the compiler
    and not have setstack instructions allow params
    what about captured params? no
      stackmakeref instr should do nothing if param missing
      stackgetref instr on missing param should just return nil

on params pop will need to only push thosed pushed, ... currently not exactly that?

on get stack offset in a function, check if stack ind < func stack start, and return nil
    if param offset refers to vararg, return vararg
on set param or make ref, add local of same name (without a copy)
    then MakeStackVarRef,GetStackVarDeref,SetStackVarDeref,CallStackVarDeref,SetStackVar will only be used on locals and not params
        only GetStackVar will be used for params, but could split it into GetStackVar(offset) and GetStackParam(param_ind)
    but in compiler can't just add local param, as can't easily remove them if wanting to recompile (not that you would)
        should instead add the local params at the instr output, func start,
        during calc vars, can calc how many locals needed for params (ones that are captured, and/or set)
            slightly wasteful on the stack for ones that are captured, since will need a new stack push for those, leaving the old val alone
    what about varag,
        can't really set a vararg?
        only set its varag[ind], which uses set_field(vararg,ind,val), but can't really detect that

        btw anything captured needs to be copied, so when vararg is captured, is converted into an array
            which might be confusing, since will be vararg if not captured, and array if captured
            currently vararg is just a local var, if set will just not be a vararg anymore

need to add copies in instructions for params, set var, get var,
  not return var since will be copied when stored, except for machine run's return
*/
// use super::types::*;
use super::super::primitive_types::*;

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum JmpCond {
    None,
    True,False,
    Undefined,NotUndefined,
    Nil, NotNil,
}

impl JmpCond {
    pub fn not(&self) -> Self {
        match self {
            Self::None => Self::None,
            Self::True => Self::False,
            Self::False => Self::True,
            Self::Undefined => Self::NotUndefined,
            Self::NotUndefined => Self::Undefined,
            Self::Nil => Self::NotNil,
            Self::NotNil => Self::Nil,
        }
    }
}

pub type SymbolInd = u16;
pub type InstrPos = u32;

#[derive(Debug,)]
pub enum Instruction {
    Include(Arc<PathBuf>),

    Jmp{ cond:JmpCond, instr_pos:InstrPos , },

    ResultSymbol(SymbolInd),
    ResultInt(IntVal),
    ResultFloat(FloatVal),
    ResultVararg,
    ResultBool(bool),
    ResultNil,
    ResultVoid,
    ResultUndefined,
    ResultFunc{lambda_ind:u16,captures_num:u16},

    MakeStackVarRef{stack_offset:u16,},
    SetStackVarDeref{stack_offset:u16,init:bool,allow_void:bool},
    GetStackVarDeref{stack_offset:u16,allow_undefined:bool,},

    SetStackVar{stack_offset:u16,allow_void:bool},
    GetStackVar{stack_offset:u16,allow_undefined:bool,},

    StackPush,
    StackLocals(u16), //amount
    StackPop(u16), //amount
    StackSwap,
    StackRotRight,
    StackRotLeft,
    StackDup,

    GetConst{symbol_ind: SymbolInd },

    CallMethod {
        symbol_ind: SymbolInd,
        params_num: u16,
        const_fallback: bool,
        is_tail: bool,
        is_try: bool,
    },
    CallResult {
        params_num: u16,
        call_name_ind: Option<SymbolInd>,
        is_tail: bool,
    },


}

//(usize,usize),//lambda_ind,captures_num
 //(usize), //stack_offset,
 //(usize,bool,bool), //stack_offset, init,allow_void
//(usize,bool), //stack_offset,allow_void
//currently rot right, but rot left would be more useful, only need single rot for set_field instead of 2

 //(StringVal,), //symbol_ind, get_global //GetGlobalVarOrConst


 //(usize, Option<StringVal>), //params_num,call_name

    // // CallMethod{name:StringVal,method_ind:usize,params_num:usize}, //(StringVal,usize), //symbol_ind, params_num
    // TryCallMethod{name:StringVal,method_ind:usize,params_num:usize,is_tail: bool}, //symbol_ind, params_num

    // // CallMethodOrResult{name:StringVal,method_ind:usize,params_num:usize}, //(StringVal,usize), //symbol_ind, params_num
    // // CallResultOrMethod {name:StringVal,method_ind:usize,params_num:usize, is_tail: bool, reversed:bool,},

    // CallMethodOrField{name:StringVal,method_ind:usize,params_num:usize, is_tail: bool},
    // // CallMethodOrConst{name:StringVal,method_ind:usize,params_num:usize, is_tail: bool}, //(StringVal,usize), //symbol_ind, params_num





    // CallStackVarDeref(usize,usize, Option<StringVal>), //stack_offset, params_num, call_name

    // ResultSymbol(&'static str),
    // ResultCustomUnmanaged(Box<dyn Any>),
    // ResultVararg,
    // ResultCopy,
    // StackMakeRef,
    // Deref,
    // SetStackDeref,


    // GetStackParam(usize), //param_ind,
    // StackDup(usize), //stack_offset,

    // GetGlobalVarRef(StringVal), //symbol_ind, read,write,call //readonly
    // GetGlobalAccessRef(StringVal), //symbol_ind
    // DeclGlobalVar(StringVal), //symbol_ind ////, store
    // SetGlobalVar(StringVal), //symbol_ind
    // GetGlobalVarOrConst(StringVal,), //symbol_ind, get_global
    // CallGlobalOrMethod(StringVal,usize), //symbol_ind, params_num //
    // GetGlobalOrConstOrCallMethod(StringVal,bool), //symbol_ind, get_global


    // HasMethod(usize), //symbol_ind,
    // GetFields(usize), //params_num
    // SetFields(usize), //params_num

    // GetField{is_field_symbol:bool}, //is_field_static //what is is_field_static for? if is true, then can use to call methods eg int.abc = abc(int), but if false, then int.abc is only int["abc"]
    // SetField{is_field_symbol:bool,is_last:bool,}, //is_field_static
    // CallField{params_num:usize,},