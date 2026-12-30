
// use std::{any::Any, sync::Arc};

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
// use super::super::primitive_types::*;

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum JmpCond {
    None,
    True,False,
    Undefined,NotUndefined,
    Nil, NotNil,
    Void,NotVoid,
    HasMethod,HasNotMethod,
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

            Self::Void => Self::NotVoid,
            Self::NotVoid => Self::Void,

            Self::HasMethod => Self::HasNotMethod,
            Self::HasNotMethod => Self::HasMethod,
        }
    }
}

pub type IncludeInd = u16;
pub type SymbolInd = u16;
pub type InstrPos = u32;

#[derive(Debug,Clone, Copy)]
pub enum Instruction {
    Include{include_ind:IncludeInd,loc_ind:u32,},

    Jmp{ cond:JmpCond, instr_pos:InstrPos,loc_ind:u32,},

    ResultSymbol(SymbolInd),
    ResultInt(i64), //IntVal
    ResultFloat(f64), //FloatVal
    ResultVararg,
    ResultBool(bool),
    ResultNil,
    ResultVoid,
    ResultUndefined,
    ResultFunc{
        lambda_ind:u16,
        // captures_num:u16,
        // env_offset: Option<u16>,
        has_env: bool,
    },

// Allocates a new Env with `slots_num` slots (initialized to Value::Undefined),
    // links `parent` to the Env at `parent_offset` (if Some),
    // and writes Value::Env(Arc<Env>) into `dst_offset`.
    MakeEnv {
        slots_num: u16,
        // parent_offset: Option<u16>,
        // dst_offset: u16,
        loc_ind: u32,
        has_parent: bool,
    },
    PopEnv {
        loc_ind: u32,
    },

    // Reads `env.parent^upvalues_depth.slots[slot_ind]` into the VM's `result` register
    GetEnvVar {
        // env_offset: u16,
        upvalues_depth: u16,
        slot_ind: u16,
        allow_undefined: bool,
        loc_ind: u32,
    },

    // Writes the VM's `result` register into `env.parent^upvalues_depth.slots[slot_ind]`
    // (downgrading Closure.env to Weak if it points to the target Env)
    SetEnvVar {
        // env_offset: u16,
        upvalues_depth: u16,
        slot_ind: u16,
        allow_void: bool,
        loc_ind: u32,
    },

    // MakeStackVarRef{stack_offset:u16,loc_ind:u32,},
    // SetStackVarDeref{stack_offset:u16,init:bool,allow_void:bool,loc_ind:u32,},
    // GetStackVarDeref{stack_offset:u16,allow_undefined:bool,loc_ind:u32,},

    SetStackVar{stack_offset:u16,allow_void:bool,loc_ind:u32,},
    GetStackVar{stack_offset:u16,allow_undefined:bool,loc_ind:u32,},

    StackPush{loc_ind:u32,},
    StackLocals{amount:u16,loc_ind:u32,},
    StackPop{amount:u16,loc_ind:u32,}, //doesn't put popped val on result ...
    StackSwap{loc_ind:u32,},
    StackRotRight{loc_ind:u32,},
    StackRotLeft{loc_ind:u32,},
    StackDup{loc_ind:u32,},

    GetConst{
        symbol_ind: SymbolInd,loc_ind:u32,
        allow_undefined: bool, //rename to is_try
    },

    // CallMethod {
    //     symbol_ind: SymbolInd,
    //     params_num: u16,
    //     const_fallback: bool,
    //     is_tail: bool,
    //     is_try: bool,
    //     loc_ind:u32,
    // },
    CallResult {
        params_num: u16,
        call_name_ind: Option<SymbolInd>,
        is_tail: bool,
        loc_ind:u32,
        // is_try: bool, //pop params or not

        pop_params:bool,
        use_method: bool,
        use_result: bool,
        throw_error: bool,
    },

    ResolveMethod {
        symbol_ind: SymbolInd,
        params_num: u16,
        loc_ind: u32,
    },
    // MethodError {
    //     symbol_ind: SymbolInd,
    //     params_num: u16,
    //     is_global_fallback: bool,
    //     loc_ind: u32,
    // },
    CopyResult {
        loc_ind: u32,
    },
    CopyStackOffset {
        stack_offset: u16,
        check_method: bool,
        loc_ind: u32,
    },
}
