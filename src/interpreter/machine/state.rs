use std::{collections::HashMap, sync::Arc};

use crate::{interpreter::machine::StackFrame, BuildVal, CoreType, Env, GcScope, LibScope, Machine, StringVal, Value};


#[derive(Debug, Clone)]
pub struct ResolvedMethod {
    pub name: StringVal,
    pub params_num: usize,
}


#[derive(Clone)]
pub struct MachineState {
    pub(super) cur_build: Option<BuildVal>,
    pub(super) instr_pos: usize,
    pub(super) instr_end_pos: usize,
    pub(super) result_val: Value,
    pub(super) method_val: Option<ResolvedMethod>,
    pub(super) stack: Vec<Value>,
    pub(super) stack_frames: Vec<StackFrame>,
    pub(super) error_state: bool,
    pub(super) zero_capture_closures: HashMap<(usize, usize), Value>,
    pub stack_limit: usize,
    pub(super) envs: Vec<Arc<Env>>
    // pub instr_limit: Option<usize>,
}

impl Default for MachineState {
    fn default() -> Self {
        Self {
            cur_build: None,
            instr_pos: 0,
            instr_end_pos: 0,
            result_val: Value::Nil,
            method_val:None,
            stack: Vec::new(),
            stack_frames: Vec::new(),
            error_state: false,
            zero_capture_closures: HashMap::new(),
            stack_limit: 1024,
            envs: Default::default(),
            // instr_limit: None,

        }
    }
}

impl MachineState {
    pub fn runner<'a, C: CoreType>(
        &'a mut self,
        gc_scope: &'a mut GcScope,
        lib_scope: &'a LibScope<C>,
        core_val: C::Core<'a>,
    ) -> Machine<'a, C> {
        Machine::new(self, gc_scope, lib_scope, core_val)
    }


    // pub fn set_max_steps(&mut self, instr_limit:Option<usize>) {
    //     self.instr_limit=instr_limit;
    // }


}
