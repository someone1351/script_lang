
use crate::{interpreter::machine::state::ResolvedMethod, BuildVal, StringVal, Value};

//
#[derive(Debug, Clone)]
pub enum FrameInfo {
    Main {
        build: BuildVal,
    },
    Include {
        build: BuildVal,
    },
    BuildFunc {
        // def_name: Option<StringVal>,
        call_name: Option<StringVal>,
        build: BuildVal,
        func_ind: usize,
        // // param_types: Vec<String>, // captured once on entry, or omitted if not needed
        // // capture_types: Vec<String>,
        // captures_num: usize,
        has_env: bool,
    },
    // BoundFunc {
    //     name: StringVal,
    //     param_types: Vec<String>,
    // },
}

#[derive(Debug,Clone)]
pub struct StackFrame {
    pub ret_build : Option<BuildVal>,
    pub ret_instr_ind : usize,
    pub ret_instr_end : usize,
    // pub ret_stack_size : usize,
    pub finish : bool, //for when calling machine.call(), ends after that call, otherwise if called from within machine, then don't want it to finish ...
    pub stack_params_start : usize,
    pub stack_params_num : usize,
    pub func_params_num : usize,
    pub pop_params_num: usize,
    pub info: FrameInfo,

    pub ret_method_val: Option<ResolvedMethod>,
    pub copy_writeback_stack_ind: Option<usize>,
    pub restore_result_val: Option<Value>,

    pub env_stack_len: usize,
}
