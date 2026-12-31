/*
TODO
* allow execution to be paused
* * for methods, if calling build func, how to pause?
* * * could return pause related data in context.call() return,
* * * * have a way to store that, and addtional custom user data eg for loop index
* * * * then when resuming, recall the method, providing the pause and user data

* for not enough params provided to build func call, it pushes missing nil param onto stack
* for method call, with optional params missing ... ?

* have a runtime type resolving for var decls
* * eg var a {vec3 0.0}; set a {some_method}; #where some_method()->vec3
* * methods can optionally specify a ret type, err check if ret matches specified type?
* * not viaable? eg method1(method2()) #cant specify ret for method2, have to be any

* instead of pushing missing params on stk for func calls,
** add instr eg Param(usize), that will return the correct val from the stk or nil if param missing

TODO
* want an error for setting a var to void
** put checks on set global var, local var, local var deref
** because for loop macro, stores void, and might be replaced with last val used, added allow_void to set stk instrs
*** can't rely on result_val because it is ued to calc for loop index
*** could push last val on stack, do ind calc, and then pop last val back onto result val? messy


TODO
* remove method calls on get_field ?
*/

mod stack_frame;
mod method_cache;
pub mod state;

use method_cache::*;

pub use stack_frame::*;
use state::*;

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use super::super::build::*;
use super::value::*;
use super::data::*;
use super::error::*;
use super::lib_scope::*;
use super::func_context::*;
// use super::gc_scope::*;

pub use crate::custom_type::*;
use crate::CoreType;
use crate::StringVal;



#[derive(Debug, Clone)]
pub enum RunStatus {
    Finished(Value),
    Paused,
}

impl RunStatus {
    pub fn as_val(self) -> Option<Value> {
        match self {
            RunStatus::Finished(value) => Some(value),
            RunStatus::Paused => None,
        }
    }
}
pub struct Machine<'a,C:CoreType> { //,'b
    state: &'a mut MachineState,
    // cur_build : Option<BuildT>,
    // instr_pos : usize,
    // instr_end_pos : usize,
    // result_val : Value,
    // stack : Vec<Value>,
    // stack_frames : Vec<StackFrame>,
    // error_state:bool,
    gc_scope : &'a mut GcScope,
    lib_scope : &'a LibScope<C>,
    includer : Option<Box<dyn FnMut(&Path) -> Option<BuildVal> + 'a>>, //can use lifetime a for some reason?
    const_scope:HashMap<&'a str,Value>,
    core_val:  C::Core<'a>, //google says so
    // stack_limit:usize,

    method_cache: MethodCache<C>,
    // zero_capture_closures: HashMap<(usize, usize), Value>, //google
    instr_limit: Option<usize>,
}

// //
// impl<'a, C: CoreType> std::ops::Deref for Machine<'a, C> {
//     type Target = MachineState;
//     #[inline]
//     fn deref(&self) -> &Self::Target {
//         self.state
//     }
// }

// impl<'a, C: CoreType> std::ops::DerefMut for Machine<'a, C> {
//     #[inline]
//     fn deref_mut(&mut self) -> &mut Self::Target {
//         self.state
//     }
// }

//google says so
impl<'a> Machine<'a, ()> {
    pub fn new_simple(state:&'a mut MachineState,gc_scope: &'a mut GcScope, lib_scope: &'a LibScope<()>) -> Self {
        Self::new(state,gc_scope, lib_scope, ())
    }
}

//

impl<'a,C:CoreType> Machine<'a,C> {
    pub fn new (
        state:&'a mut MachineState,
        gc_scope : &'a mut GcScope,
        lib_scope : &'a LibScope<C>,
        core_val: C::Core<'a>, //google says so
    ) -> Self
    {

        Self {
            state,
            // instr_pos : 0,
            // instr_end_pos : 0, //build.main_instruct_len,
            // cur_build: None, //Some(build.clone()),
            // result_val : Value::Nil,
            // stack : Vec::new(),
            // stack_frames : Vec::new(),
            // error_state:false,
            // stack_limit:1024,
            // zero_capture_closures: HashMap::new(),

            gc_scope,
            lib_scope,
            includer : None, //Box::new(include_resolver),
            const_scope:HashMap::new(),
            core_val,

            method_cache: MethodCache::new(),
            instr_limit:None,

        }
    }

    pub fn with_instr_limit(mut self, limit: usize) -> Self {
        self.instr_limit = Some(limit);
        self
    }
    pub fn set_instr_limit(&mut self, instr_limit:Option<usize>) {
        self.instr_limit=instr_limit;
    }


    pub fn clear(&mut self) {
        self.state.cur_build=None;
        self.state.instr_pos=0;
        self.state.instr_end_pos=0;
        self.state.error_state=false;

        self.set_result_val(&Value::Nil);
        self.state.method_val = None;

        self.state.stack.clear();
        self.state.stack_frames.clear();

        self.state.zero_capture_closures.clear();

        self.state.envs.clear();
    }

    //google says so
    pub fn core(&self) -> &C::Core<'a> {
        &self.core_val
    }

    pub fn core_mut(&mut self) -> &mut C::Core<'a> {
        &mut self.core_val
    }

    //
    pub fn set_const(&mut self,n:&'a str,v:Value) {
        if v.is_undefined() {
            self.const_scope.remove(n);
        } else {
            self.const_scope.insert(n,v.clone_root());
        }
    }

    pub fn get_constant(&self,n:&str) -> Option<Value> {
        self.const_scope.get(n).map(|x|x.clone_root()).or_else(||self.lib_scope.get_constant(n))
    }

    pub fn set_includer<F:FnMut(&Path) -> Option<BuildVal> + 'a>(&mut self,f:F) {
        self.includer=Some(Box::new(f));
    }

    pub fn gc_scope(&mut self)->&mut GcScope {
        self.gc_scope
    }

    pub fn cur_build(&self) -> Option<BuildVal> {
        self.state.cur_build.clone()
    }

    pub fn instr_pos(&self) -> usize {
        self.state.instr_pos
    }
    pub fn instr_end_pos(&self) -> usize {
        self.state.instr_end_pos
    }

    pub fn stack(&self) -> &Vec<Value> {
        &self.state.stack
    }

    pub fn stack_frames(&self) -> &Vec<StackFrame> {
        &self.state.stack_frames
    }

    pub fn result_val(&self) -> Value {
        self.state.result_val.clone_root()
    }

    pub fn result_val_ref(&self) -> &Value {
        &self.state.result_val
    }
    fn set_result_val(&mut self, v:&Value) {
        self.state.result_val=v.clone_root();
        // self.gc_scope.remove_norefs();
    }

    fn stack_frame_pop(&mut self) -> Result<bool,MachineError> {
        if let Some(stack_frame)=self.state.stack_frames.pop() {
            self.state.cur_build=stack_frame.ret_build;
            self.state.instr_pos=stack_frame.ret_instr_ind;
            self.state.instr_end_pos=stack_frame.ret_instr_end;

            self.state.method_val = stack_frame.ret_method_val;

            self.state.envs.truncate(stack_frame.env_stack_len);

            //google says so
            if stack_frame.pop_params_num > 0 { //mine used stack_params_num
                self.stack_pop_amount(stack_frame.pop_params_num)?;
            }

            //google says so
            if let FrameInfo::BuildFunc {call_name, build, func_ind, ..} = &stack_frame.info {
                if self.state.result_val.is_undefined() {
                    let def_name = build.functions.get(*func_ind)
                        .and_then(|f| f.name_ind).and_then(|i| build.symbol(i as usize));
                    let name = call_name.as_ref().or(def_name).map(|s| s.to_string());
                    return Err(MachineError::from_machine(self, MachineErrorType::FuncReturnedUndefined(name),));
                }
            }

            //google
            if let Some(target_stack_ind) = stack_frame.copy_writeback_stack_ind {
                let copied = self.result_val();
                self.set_stack_val(target_stack_ind, copied)?;
            }

            if let Some(prev_res) = stack_frame.restore_result_val {
                self.state.result_val = prev_res;
            }

            //
            Ok(stack_frame.finish)
        } else {
            Ok(true)
        }
    }

    fn stack_pop_amount(&mut self,amount:usize) -> Result<(),MachineError> {
        let stack_len = self.state.stack.len();

        if amount > stack_len {
            Err(MachineError::from_machine(self,  MachineErrorType::InvalidStackAccess(amount )))
        } else if amount==0 {
            Ok(())
        } else {
            self.state.stack.truncate(stack_len-amount);
            // self.gc_scope.remove_norefs();
            Ok(())
        }
    }

    pub fn get_stack_val(&self,stack_ind:usize) -> Result<Value,MachineError> {
        let stack_len = self.state.stack.len();

        if stack_ind >= stack_len {
            return Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(stack_ind-stack_len) ));
        }

        Ok(self.state.stack.get(stack_ind).unwrap().clone_root())
    }

    fn set_stack_val(&mut self,stack_ind:usize, v:Value) -> Result<(),MachineError> {
        let stack_len = self.state.stack.len();

        if stack_ind >= stack_len {
            return Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(stack_ind-stack_len) ));
        }

        *self.state.stack.get_mut(stack_ind).unwrap()=v.clone_root();
        // self.gc_scope.remove_norefs();
        Ok(())
    }

    fn set_stack_offset_val(&mut self,stack_offset_ind:usize, v:Value) -> Result<(),MachineError> {
        let stack_len = self.state.stack.len();

        if stack_offset_ind >= stack_len {
            return Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(stack_offset_ind) ));
        }

        let stack_ind=stack_len - stack_offset_ind - 1;
        *self.state.stack.get_mut(stack_ind).unwrap()=v.clone_root();

        // self.gc_scope.remove_norefs();
        Ok(())
    }

    fn push_stack_val(&mut self,v:Value) -> Result<(),MachineError> {
        if v.is_void() { //not necessary?
            return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
        }

        if self.state.stack.len()+1>self.state.stack_limit{
            return Err(MachineError::from_machine(self, MachineErrorType::StackLimitReached(self.state.stack.len()+1)));
        }

        self.state.stack.push(v.clone_root());
        Ok(())
    }

    fn get_stack_offset_val(&self,stack_offset_ind:usize) -> Result<Value,MachineError> {
        self.get_stack_offset_val_ref(stack_offset_ind).map(|x|x.clone_root())
    }

    fn get_stack_offset_val_ref(&self,stack_offset_ind:usize) -> Result<&Value,MachineError> {
        let stack_len = self.state.stack.len();

        if stack_offset_ind < stack_len {
            let stack_ind=stack_len - stack_offset_ind - 1;

            Ok(self.state.stack.get(stack_ind).unwrap())
        } else {
            Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(stack_offset_ind) ))
        }
    }
    // fn stack_params_iter(&self, params_num : usize) -> impl DoubleEndedIterator<Item=&Value> {
    //     let params_start = self.state.stack.len()-params_num;
    //     self.state.stack[params_start..].iter().rev()
    // }

    fn get_stack_param_types(&self,params_num : usize) -> Vec<String> {
        self.state.stack[self.state.stack.len() - params_num .. self.state.stack.len()].iter().rev().map(|x|x.type_string()).collect()
    }

    fn stack_param_get(&self, params_num : usize, param_ind : usize) -> Value { //used by bound funcs (rust funcs)
        let params_start = self.state.stack.len()-params_num;
        let stack_ind = params_start + params_num - param_ind - 1;
        self.state.stack.get(stack_ind).unwrap().clone_root()
    }

    fn stack_param_set(&mut self, params_num : usize, param_ind : usize, value:Value) { //used by bound funcs (rust funcs)
        let params_start = self.state.stack.len()-params_num;
        let stack_ind = params_start + params_num - param_ind - 1;
        self.set_stack_val(stack_ind, value).unwrap();
    }

    fn stack_push_params<I:AsRef<[Value]>>(&mut self,params : I) -> Result<usize,MachineError> {
        let params=params.as_ref().to_vec();
        let params_num=params.len();

        if params.iter().any(|v| v.is_void()) {
            return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
        }

        if self.state.stack.len()+params_num>self.state.stack_limit{
            return Err(MachineError::from_machine(self, MachineErrorType::StackLimitReached(self.state.stack.len()+params_num)));
        }

        self.state.stack.extend(params.into_iter().rev());
        Ok(params_num)
    }

    //
    fn stack_swap(&mut self) -> Result<(),MachineError> {
        let stack_len = self.state.stack.len();
        if stack_len<2 {return Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(2) ));}
        self.state.stack.swap(stack_len-1, stack_len-2);
        Ok(())
    }

    fn stack_rot_right(&mut self) -> Result<(),MachineError> {
        let stack_len = self.state.stack.len();
        if stack_len<3 {return Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(3) ));}
        self.state.stack[stack_len-3 ..].rotate_right(1);
        Ok(())
    }

    fn stack_rot_left(&mut self) -> Result<(),MachineError> {
        let stack_len = self.state.stack.len();
        if stack_len<3 {return Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(3) ));}
        self.state.stack[stack_len-3 ..].rotate_left(1);
        Ok(())
    }

    //
    fn run(&mut self) -> Result<bool,MachineError> {
        let mut steps: usize = 0;

        loop {
            //
            if self.state.instr_pos>self.state.instr_end_pos {
                panic!("scriptlang, machine, instr ind ({}) incremented past end ({})",self.state.instr_pos,self.state.instr_end_pos);
            }

            //
            if self.state.instr_pos == self.state.instr_end_pos {
                if self.stack_frame_pop()?  { //at end of program
                    // break;
                    //  return Ok(RunStatus::Finished(self.result_val()));
                    return Ok(true);
                }
            } else { //if self.instr_ind <= self.instr_end
                if let Some(instr_limit) = self.instr_limit {
                    if steps >= instr_limit {
                        // return Ok(RunStatus::Paused);
                        return Ok(false)
                    }
                }

                self.step()?;
                steps += 1;
            }
        }

        // Ok(())
    }

    fn step(&mut self) -> Result<(),MachineError> {
        let cur_build=self.state.cur_build.as_ref().unwrap();

        match cur_build.instructions[self.state.instr_pos] {
            Instruction::Jmp{cond,instr_pos, ..} => {


                //
                let instr_pos=instr_pos as usize;
                let instr_len=self.state.cur_build.as_ref().unwrap().instructions.len();

                if instr_pos > instr_len {
                    return Err(MachineError::from_machine(self, MachineErrorType::JmpErr(instr_pos)));
                }

                if
                    !matches!(cond,
                        JmpCond::None |
                        JmpCond::HasMethod | JmpCond::HasNotMethod |
                        JmpCond::Void | JmpCond::NotVoid
                    ) && //google
                    self.result_val_ref().is_void()
                {
                    return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
                }

                let b= match cond {
                    JmpCond::None => true,
                    JmpCond::True => self.result_val_ref().as_bool(),
                    JmpCond::False => !self.result_val_ref().as_bool(),
                    JmpCond::Undefined => self.result_val_ref().is_undefined(),
                    JmpCond::NotUndefined => !self.result_val_ref().is_undefined(),
                    JmpCond::Nil => self.result_val_ref().is_nil(),
                    JmpCond::NotNil => !self.result_val_ref().is_nil(),
                    JmpCond::Void => self.result_val_ref().is_void(),
                    JmpCond::NotVoid => !self.result_val_ref().is_void(),
                    JmpCond::HasMethod => self.state.method_val.is_some(),
                    JmpCond::HasNotMethod => self.state.method_val.is_none(),
                };

                if b {
                    self.state.instr_pos=instr_pos;
                    return Ok(());
                }
            }
            Instruction::ResultUndefined => {
                self.set_result_val(&Value::Undefined);
            }
            Instruction::ResultBool(v)  => {
                self.set_result_val(&Value::Bool(v));
            }
            Instruction::ResultInt(v)  => {
                let v=v.into();
                self.set_result_val(&Value::Int(v));
            }
            Instruction::ResultFloat(v)  => {
                let v=v.into();
                self.set_result_val(&Value::Float(v));
            }
            Instruction::ResultVoid => {
                self.set_result_val(&Value::Void);
            }
            Instruction::ResultNil => {
                self.set_result_val(&Value::Nil);
            }
            Instruction::ResultSymbol(symbol_ind)  => {
                let symbol_ind=symbol_ind as usize;
                let symbol = self.state.cur_build.as_ref().unwrap().symbols[symbol_ind].clone();

                self.set_result_val(&Value::String(symbol));
            }
            Instruction::ResultVararg => {
                self.set_result_val(&Value::custom_unmanaged(Vararg));
            }

            // Instruction::ResultFunc{ lambda_ind:func_ind, captures_num } => {
            //     let func_ind=func_ind as usize;
            //     let captures_num=captures_num as usize;

            //     if captures_num==0 {
            //         //google
            //         let build = self.state.cur_build.as_ref().unwrap();
            //         let key = (build.as_ptr_usize(), func_ind);

            //         let v = self.state.zero_capture_closures.entry(key)
            //             .or_insert_with(|| Value::custom_unmanaged(Closure {
            //                 captures: Vec::new(), build: build.clone(), func_ind,
            //             }) ).clone();
            //         self.set_result_val(&v);
            //     } else {
            //         let captures=self.stack_params_iter(captures_num).rev()
            //             .map(|capture|capture.clone_leaf())
            //             .collect::<Vec<_>>();

            //         //google
            //         let has_managed = captures.iter().any(|c| c.is_managed());

            //         //
            //         self.stack_pop_amount(captures_num)?;
            //         let closure=Closure{ captures, build: self.state.cur_build.clone().unwrap(), func_ind, };


            //         //
            //         if !has_managed //captures_num==0
            //         {
            //             self.set_result_val(&Value::custom_unmanaged(closure));
            //         } else {
            //             let v=Value::custom_managed(closure, self.gc_scope);
            //             self.set_result_val(&v);
            //         }
            //     }
            // }
            Instruction::ResultFunc { lambda_ind: func_ind } => {
                let func_ind = func_ind as usize;
                let build = self.state.cur_build.as_ref().unwrap();

                let capture_inds = &build.functions[func_ind].capture_env_inds;

                // if !has_env

                if capture_inds.is_empty()
                {
                    let key = (build.as_ptr_usize(), func_ind);
                    let v = self.state.zero_capture_closures
                        .entry(key)
                        .or_insert_with(|| {
                            Value::custom_unmanaged(Closure {envs: Box::new([]),build: build.clone(),func_ind,})
                        })
                        .clone();
                    self.set_result_val(&v);
                } else {
                    // let env = self
                    //     .state
                    //     .envs
                    //     .last()
                    //     .expect("ResultFunc has_env=true with empty envs")
                    //     .clone();

                let base = self.state.stack_frames.last().map(|f| f.env_stack_len).unwrap_or(0);
                let envs = capture_inds.iter()
                    .map(|&ind| EnvRef::Strong(self.state.envs[base + ind as usize].clone()))
                    .collect::<Vec<_>>()
                    .into_boxed_slice();

                    let closure = Closure {
                        // env: Some(EnvRef::Strong(env)),
                        envs,
                        build: build.clone(),
                        func_ind,
                    };
                    self.set_result_val(&Value::custom_unmanaged(closure));
                }
            }
            // Instruction::MakeEnv {
            //     slots_num,
            //     has_parent,
            //     ..
            // } => {
            //     let parent = if has_parent {
            //         Some(
            //             self.state
            //                 .envs
            //                 .last()
            //                 .expect("MakeEnv has_parent=true with empty envs")
            //                 .clone(),
            //         )
            //     } else {
            //         None
            //     };
            //     self.state.envs.push(Env::new(slots_num as usize, parent));
            // }
            Instruction::MakeEnv { slots_num, .. } => {
                self.state.envs.push(Env::new(slots_num as usize));
            }

            // Instruction::PopEnv { .. } => {
            //     self.state.envs.pop().expect("PopEnv with empty envs");
            // }
            Instruction::PopEnv { amount, .. } => {
                let new_len = self.state.envs.len().checked_sub(amount as usize).expect("PopEnv underflow");
                self.state.envs.truncate(new_len);
            }
            Instruction::GetEnvVar {
                // upvalues_depth,
                env_ind,
                slot_ind,
                allow_undefined,
                ..
            } => {
                // let cur_env = self
                //     .state
                //     .envs
                //     .last()
                //     .expect("GetEnvVar with empty envs");
                // let target_env = cur_env.ancestor(upvalues_depth as usize);

                let base = self.state.stack_frames.last().map(|f| f.env_stack_len).unwrap_or(0);
                let target_env = &self.state.envs[base + env_ind as usize];

                let mut v = target_env.slots[slot_ind as usize]
                    .lock()
                    .unwrap()
                    .clone_leaf();
                if !allow_undefined && v.is_undefined() {
                    return Err(MachineError::from_machine(
                        self,
                        MachineErrorType::GetUndefinedVar,
                    ));
                }
                // Upgrade Weak(Env) -> Strong(Env) when reading a cyclic closure out of an Env slot
                if let Some(custom) = v.get_custom() {
                    if let Ok(closure) = custom.data_clone::<Closure>() {
                        // if matches!(closure.env, Some(EnvRef::Weak(_))) {
                        //     let upgraded = closure.env.as_ref().and_then(|e| e.to_strong()).ok_or_else(
                        //         || MachineError::from_machine(self, MachineErrorType::GetUndefinedVar),
                        //     )?;
                        //     v = Value::custom_unmanaged(Closure {
                        //         env: Some(upgraded),
                        //         build: closure.build,
                        //         func_ind: closure.func_ind,
                        //     });
                        // }

                        if closure.envs.iter().any(|e| matches!(e, EnvRef::Weak(_))) {
                            let upgraded = closure
                                .envs
                                .iter()
                                .map(|e| {
                                    e.to_strong().ok_or_else(|| {
                                        MachineError::from_machine(self, MachineErrorType::GetUndefinedVar)
                                    })
                                })
                                .collect::<Result<Vec<_>, _>>()?
                                .into_boxed_slice();
                            v = Value::custom_unmanaged(Closure {
                                envs: upgraded,
                                build: closure.build,
                                func_ind: closure.func_ind,
                            });
                        }
                    }
                }
                self.set_result_val(&v);
            }
            Instruction::SetEnvVar {
                // upvalues_depth,
                env_ind,
                slot_ind,
                allow_void,
                ..
            } => {
                if !allow_void && self.result_val_ref().is_void() {
                    return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
                }
                let mut to_val = self.result_val();

                if to_val.is_void() && !self.result_val_ref().is_void() {
                    return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
                }

                // let cur_env = self
                //     .state
                //     .envs
                //     .last()
                //     .expect("SetEnvVar with empty envs");
                // let target_env = cur_env.ancestor(upvalues_depth as usize);

                let base = self.state.stack_frames.last().map(|f| f.env_stack_len).unwrap_or(0);
                let target_env = &self.state.envs[base + env_ind as usize];

                // Break same-scope cycles: if storing a Closure whose Strong(Env) points to `target_env`,
                // downgrade it to Weak(Env) inside `target_env.slots`.
                if let Some(custom) = to_val.get_custom() {
                    if let Ok(closure) = custom.data_clone::<Closure>() {
                        // if let Some(EnvRef::Strong(ref c_env)) = closure.env {
                        //     if Arc::ptr_eq(c_env, target_env) {
                        //         to_val = Value::custom_unmanaged(Closure {
                        //             env: Some(EnvRef::Weak(Arc::downgrade(c_env))),
                        //             build: closure.build,
                        //             func_ind: closure.func_ind,
                        //         });
                        //     }
                        // }
                        let has_cycle = closure
                            .envs
                            .iter()
                            .any(|e| matches!(e, EnvRef::Strong(c_env) if Arc::ptr_eq(c_env, target_env)));
                        if has_cycle {
                            let downgraded = closure
                                .envs
                                .iter()
                                .map(|e| match e {
                                    EnvRef::Strong(c_env) if Arc::ptr_eq(c_env, target_env) => {
                                        EnvRef::Weak(Arc::downgrade(c_env))
                                    }
                                    other => other.clone(),
                                })
                                .collect::<Vec<_>>()
                                .into_boxed_slice();
                            to_val = Value::custom_unmanaged(Closure {
                                envs: downgraded,
                                build: closure.build,
                                func_ind: closure.func_ind,
                            });
                        }
                    }
                }
                *target_env.slots[slot_ind as usize].lock().unwrap() = to_val;
            }

            Instruction::StackPush{ ..} => {

                let v=self.result_val();
                self.push_stack_val(v)?;
            }
            Instruction::StackDup{ ..} => {

                let v = self.get_stack_offset_val(0)?;
                self.push_stack_val(v)?;
                // self.debugger.set_stack_from_last(); //what does this do?
            }
            Instruction::StackLocals{amount, ..} => {


                for _ in 0..amount {
                    self.push_stack_val(Value::Undefined)?; //have Value::Undefined ?
                }
            }
            Instruction::StackPop{amount, ..} => {

                let amount=amount as usize;
                self.stack_pop_amount(amount)?;
                self.gc_scope.remove_norefs();
            }
            Instruction::StackSwap{ ..} => {

                self.stack_swap()?;
            }
            Instruction::StackRotRight{ ..} => {

                self.stack_rot_right()?;
            }
            Instruction::StackRotLeft{ ..} => {

                self.stack_rot_left()?;
            }
            Instruction::SetStackVar{ stack_offset, allow_void, ..} => {

                let stack_offset=stack_offset as usize;
                // let result_val=self.result_val();

                if !allow_void && self.result_val_ref().is_void() {
                    return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
                }

                // //should be cloning result_val as root?
                // let v=if self.result_val_ref().is_void() {
                //     // result_val.clone_root() //don't copy
                //     self.result_val()
                // } else {
                //     // self.copy_val(self.result_val())? //.clone_root() //should be root, since on stack //should already be root?
                //     self.result_val()
                // };

                let v=self.result_val();

                //so if copy returns void, then error, but if result val was void, and allow void, then ok
                if v.is_void() && !self.result_val_ref().is_void()  {
                    return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
                }

                self.set_stack_offset_val(stack_offset, v)?;
            }
            Instruction::GetStackVar{ stack_offset, allow_undefined, ..} => {

                let stack_offset=stack_offset as usize;
                let v = self.get_stack_offset_val(stack_offset)?;

                if !allow_undefined && v.is_undefined() {
                    return Err(MachineError::from_machine(self, MachineErrorType::GetUndefinedVar));
                }

                self.set_result_val(&v);
            }
            // Instruction::MakeStackVarRef{ stack_offset, ..} => {

            //     let stack_offset=stack_offset as usize;
            //     // let v = self.copy_val()?.clone_leaf(); //why copy?
            //     let v=self.get_stack_offset_val(stack_offset)?.clone_leaf();
            //     let v2=Value::custom_managed_mut(v, self.gc_scope);
            //     self.set_stack_offset_val(stack_offset, v2)?;
            // }
            // Instruction::SetStackVarDeref{ stack_offset, init, allow_void, ..} => {

            //     let stack_offset=stack_offset as usize;
            //     // let result_val=self.result_val();

            //     //
            //     if !allow_void && self.result_val_ref().is_void() {
            //         return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
            //     }

            //     //
            //     // let to_val=self.copy_val(self.result_val())?; //.clone_leaf() //why copy ? because sets always copy?
            //     let to_val=self.result_val();

            //     if to_val.is_void() && !self.result_val_ref().is_void()  {
            //         return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
            //     }

            //     //
            //     let custom=self.get_stack_offset_val(stack_offset)?.as_custom();

            //     custom.with_data_mut_ext(|data:&mut Value|{
            //         if !init && data.is_undefined() {
            //             Err(MachineError::from_machine(self, MachineErrorType::SetUndefinedVar ))
            //         } else {
            //             *data=to_val;
            //             Ok(())
            //         }
            //     }).map_err(|e| e.with_machine(self))?;
            // }
            // Instruction::GetStackVarDeref{ stack_offset, allow_undefined, ..} => {

            //     let stack_offset=stack_offset as usize;
            //     let custom=self.get_stack_offset_val(stack_offset)?.as_custom();

            //     custom.with_data_ref_ext(|data:& Value|{
            //         if !allow_undefined && data.is_undefined() {
            //             return Err(MachineError::from_machine(self, MachineErrorType::GetUndefinedVar ));
            //         }

            //         // let v=self.copy_val(data.clone_leaf())?; //leaf, to skip incr root count //why copy?
            //         let v=data.clone_leaf();
            //         self.set_result_val(&v);
            //         Ok(())
            //     }).map_err(|e| e.with_machine(self))?;
            // }

            Instruction::GetConst{symbol_ind,allow_undefined, ..} => {

                let symbol_ind=symbol_ind as usize;
                let cur_build = self.state.cur_build.as_ref().unwrap();
                let symbol=&cur_build.symbols[symbol_ind];

                if let Some(v)=self.get_constant(symbol) {
                    self.set_result_val(&v);
                } else if allow_undefined {
                    self.set_result_val(&Value::Undefined);
                } else {
                    return Err(MachineError::from_machine(self, MachineErrorType::ConstNotFound(symbol.to_string()) ));
                }
            }
            Instruction::Include { include_ind, ..} => { //google says so

                let include_ind = include_ind as usize;
                let include_path = self.state.cur_build.as_ref().unwrap().include_path(include_ind).unwrap();

                let is_current = self.state
                    .cur_build
                    .as_ref()
                    .and_then(|b| b.path.as_deref())
                    .is_some_and(|p| p == include_path.as_path());

                let is_in_frames = self.state.stack_frames.iter().any(|frame| {
                    let frame_build = match &frame.info {
                        FrameInfo::Include { build } | FrameInfo::Main { build } => Some(build),
                        FrameInfo::BuildFunc { .. } => None,
                    };

                    frame_build
                        .and_then(|b| b.path.as_deref())
                        .is_some_and(|p| p == include_path.as_path())
                });

                if is_current || is_in_frames {
                    return Err(MachineError::from_machine(
                        self,
                        MachineErrorType::CircularInclude(include_path.clone()),
                    ));
                }

                let Some(include_build) = self.includer.as_mut().and_then(|x| x(include_path.as_path())) else {
                    return Err(MachineError::from_machine(
                        self,
                        MachineErrorType::IncludeResolveError(include_path.clone()),
                    ));
                };

                self.state.stack_frames.push(StackFrame {
                    ret_build: self.state.cur_build.clone(),
                    ret_instr_ind: self.state.instr_pos + 1,
                    ret_instr_end: self.state.instr_end_pos,
                    stack_params_num: 0,
                    finish: false,
                    stack_params_start: self.state.stack.len(),
                    func_params_num: 0,
                    info: FrameInfo::Include { build: include_build.clone() },
                    pop_params_num: 0,

                    ret_method_val: self.state.method_val.take(),
                    copy_writeback_stack_ind: None,
                    restore_result_val: None,

                    env_stack_len: self.state.envs.len(),
                });

                self.state.cur_build = Some(include_build);
                self.state.instr_pos = 0;
                self.state.instr_end_pos = self.state.cur_build.as_ref().unwrap().main_instruct_len as usize;

                self.set_result_val(&Value::Void);

                return Ok(());
            }


            // //google says so
            // Instruction::CallMethod {
            //     // name: symbol,
            //     // method_ind,
            //     params_num,
            //     const_fallback,
            //     is_tail,
            //     is_try,
            //     symbol_ind,
            //     ..
            // } => {

            //     //
            //     let symbol_ind = symbol_ind as usize;
            //     let params_num = params_num as usize;

            //     // 1. Fast path: inline-cached method lookup

            //     if let Some(entry) = self.get_cached_method(symbol_ind, params_num)
            //     {
            //         // let symbol=self.cur_build.as_ref().unwrap().symbols[symbol_ind].clone();

            //         // if self.inner_call_vm_method_entry(params_num, &entry, !is_try, is_tail)?
            //         if self.inner_call_bound_func(params_num, &entry, !is_try, is_tail, true, false)?
            //         {
            //             return Ok(());
            //         }
            //     }
            //     // 2. Fallback: global/lib constant lookup (for unqualified calls)
            //     else if const_fallback {
            //         let symbol=&self.state.cur_build.as_ref().unwrap().symbols[symbol_ind];

            //         if let Some(v) = self.get_constant(symbol.as_str()) {
            //             // if self.inner_call_value(params_num, v, false, Some(symbol.clone()), is_tail)? {
            //             //     return Ok(());
            //             // }
            //             return self.inner_call_value(params_num, v, false, Some(symbol.clone()), is_tail);
            //         } else if is_try {
            //             self.set_result_val(&Value::Undefined);
            //         } else {
            //             let param_types = self.get_stack_param_types(params_num);
            //             return Err(MachineError::from_machine(self,MachineErrorType::GlobalFuncOrMethodNotFound(symbol.to_string(), param_types),));
            //         }
            //     }
            //     // 3. Try-call miss: leave params on stack and set result_val = Undefined
            //     else if is_try {
            //         self.set_result_val(&Value::Undefined);
            //     }
            //     // 4. Required method miss
            //     else {
            //         let symbol=&self.state.cur_build.as_ref().unwrap().symbols[symbol_ind];
            //         let param_types = self.get_stack_param_types(params_num);
            //         return Err(MachineError::from_machine(self,MachineErrorType::MethodNotFound(symbol.to_string(), param_types),));
            //     }
            // }

            // Instruction::CallResult{
            //     params_num,
            //     // call_name,
            //     is_tail,
            //     call_name_ind,
            //     ..
            // }
            // => {
            //     let call_name = call_name_ind.map(|ind| {
            //         self.state.cur_build.as_ref().unwrap().symbols[ind as usize].clone()
            //     });

            //     let params_num=params_num as usize;
            //     // let call_name_ind=call_name_ind.map(|x|x as usize);
            //     // let is_tail=*is_tail;
            //     let v = self.result_val();

            //     // if self.inner_call_value(params_num,v,false, call_name, is_tail)? { //google says so
            //     //     return Ok(()); //continue;
            //     // }

            //     return self.inner_call_value(params_num,v,false, call_name, is_tail); //continue;
            // }

            //google
            // Instruction::CallResult { params_num, is_tail, call_name_ind,  .. } => { //is_try,
            //     let params_num = params_num as usize;
            //     if let Some(resolved) = self.state.method_val.take() {
            //         let params_start = self.state.stack.len() - params_num;
            //         let param_slice = ParamSlice::Reversed(&self.state.stack[params_start..]);
            //         if let Some(entry) = self
            //             .lib_scope
            //             .get_method_entry_by_name(resolved.name.as_str(), param_slice)
            //         {
            //             if self.inner_call_bound_func(params_num, &entry,
            //                 true,// !is_try,
            //                 is_tail, true, false)? {
            //                 return Ok(());
            //             }
            //         // } else if is_try {
            //         //     self.stack_pop_amount(params_num)?;
            //         //     self.set_result_val(&Value::Undefined);
            //         } else {
            //             let param_types = self.get_stack_param_types(params_num);
            //             return Err(MachineError::from_machine(
            //                 self,
            //                 MachineErrorType::MethodNotFound(resolved.name.to_string(), param_types),
            //             ));
            //         }
            //     // } else if is_try && self.result_val_ref().is_undefined() {
            //     //     self.stack_pop_amount(params_num)?;
            //     //     self.set_result_val(&Value::Undefined);
            //     } else {
            //         let call_name = call_name_ind.map(|ind| {
            //             self.state.cur_build.as_ref().unwrap().symbols[ind as usize].clone()
            //         });
            //         let v = self.result_val();
            //         self.inner_call_value(params_num, v, false, call_name, is_tail)?;
            //         return Ok(());
            //     }
            // }
            Instruction::CallResult {
                params_num,
                call_name_ind,
                use_method,
                use_result,
                throw_error,
                is_tail,
                pop_params,
                ..
            } => {
                let params_num = params_num as usize;
                let call_name = call_name_ind.map(|ind| {
                    self.state.cur_build.as_ref().unwrap().symbols[ind as usize].clone()
                });

                if use_method {
                    if let Some(resolved) = self.state.method_val.take() {
                        let params_start = self.state.stack.len() - params_num;
                        let param_slice = ParamSlice::Reversed(&self.state.stack[params_start..]);
                        if let Some(entry) = self
                            .lib_scope
                            .get_method_entry_by_name(&resolved.name, param_slice)
                        {
                            if self.inner_call_bound_func(params_num, &entry, pop_params  , is_tail, true, false)? {
                                return Ok(());
                            }
                            self.state.instr_pos += 1;
                            return Ok(());
                        }
                    }
                }

                if use_result && !self.result_val_ref().is_undefined() {
                    let v = self.result_val();
                    self.inner_call_value(params_num, v, false, call_name, is_tail,pop_params)?;
                    return Ok(());
                }

                if !throw_error {
                    if pop_params {
                        self.stack_pop_amount(params_num)?;
                    }
                    self.set_result_val(&Value::Undefined);
                } else {
                    let name = call_name.map(|s| s.to_string()).unwrap_or_default();
                    let param_types = self.get_stack_param_types(params_num);
                    let err = if use_method && use_result {
                        MachineErrorType::ConstOrMethodNotFound(name, param_types)
                    } else {
                        MachineErrorType::MethodNotFound(name, param_types)
                    };
                    return Err(MachineError::from_machine(self, err));
                }
            }

            //google
            Instruction::ResolveMethod { symbol_ind, params_num, .. } => {
                let symbol_ind = symbol_ind as usize;
                let params_num = params_num as usize;
                if let Some(entry) = self.get_cached_method(symbol_ind, params_num) {
                    self.state.method_val = Some(ResolvedMethod {
                        name: entry.name.clone(),
                        params_num,
                    });
                } else {
                    self.state.method_val = None;
                }
            }
            // //google
            // Instruction::MethodError { symbol_ind, params_num, is_global_fallback, .. } => {
            //     let symbol_ind = symbol_ind as usize;
            //     let params_num = params_num as usize;
            //     let symbol = self.state.cur_build.as_ref().unwrap().symbols[symbol_ind].to_string();
            //     let param_types = self.get_stack_param_types(params_num);
            //     let err = if is_global_fallback {
            //         MachineErrorType::GlobalFuncOrMethodNotFound(symbol, param_types)
            //     } else {
            //         MachineErrorType::MethodNotFound(symbol, param_types)
            //     };
            //     return Err(MachineError::from_machine(self, err));
            // }


            //google
            Instruction::CopyResult { .. } => {
                let v = self.result_val();
                if self.invoke_copy(v, None)? {
                    return Ok(());
                }
            }
            Instruction::CopyStackOffset { stack_offset, check_method, .. } => {
                let offset = stack_offset as usize;
                let should_copy = if !check_method {
                    true
                } else if let Some(resolved) = &self.state.method_val {
                    let params_start = self.state.stack.len() - resolved.params_num;
                    let param_slice = ParamSlice::Reversed(&self.state.stack[params_start..]);
                    self.lib_scope
                        .get_method_entry_by_name(&resolved.name, param_slice)
                        .map(|entry| {
                            let arg = entry
                                .args_path
                                .get(offset)
                                .or_else(|| if entry.variadic { entry.args_path.last() } else { None });
                            arg.is_some_and(|a| a.is_custom_not_ref())
                        })
                        .unwrap_or(false)
                } else {
                    // !self.result_val_ref().is_undefined()
                    self.result_val_ref().is_custom::<Closure>()
                };

                if should_copy {
                    let stack_len = self.state.stack.len();
                    if offset >= stack_len {
                        return Err(MachineError::from_machine(
                            self,
                            MachineErrorType::InvalidStackAccess(offset),
                        ));
                    }
                    let target_ind = stack_len - offset - 1;
                    let v = self.get_stack_val(target_ind)?;
                    if self.invoke_copy(v, Some(target_ind))? {
                        return Ok(());
                    }
                }
            }
        }

        //
        self.state.instr_pos+=1;

        //
        Ok(())
    }

    //
    // fn copy_val(&mut self, v:Value) -> Result<Value,MachineError> {
    //     if !v.is_custom_any() {return Ok(v);} //should only use copy on customs?

    //     // Ok(self.inner_try_call_method_wparams("copy", vec![v.clone_root()])?.unwrap_or(v))

    //     //google says so
    //     let params_num = self.stack_push_params([v.clone_root()])?;
    //     let params_start = self.state.stack.len() - params_num;

    //     if let Some(entry) = self.lib_scope.get_method_entry_by_id(COPY_METHOD_ID, ParamSlice::Reversed(&self.state.stack[params_start..])) {
    //         self.inner_call_bound_func(params_num, &entry, true, false, true, false)?; //
    //         Ok(self.result_val())
    //     } else {
    //         self.stack_pop_amount(params_num)?;
    //         Ok(v)
    //     }
    // }

    //google
    /// Copies `v`.
    /// - If `target_stack_ind` is `None`, writes the copied value into `result_val`.
    /// - If `target_stack_ind` is `Some(ind)`, writes the copied value into `stack[ind]` and preserves `result_val`.
    /// Returns `Ok(true)` if a `BuildFunc` frame was pushed (caller should `return Ok(())` from `step()`),
    /// or `Ok(false)` if completed synchronously.
    fn invoke_copy(
        &mut self,
        v: Value,
        target_stack_ind: Option<usize>,
    ) -> Result<bool, MachineError> {
        if !v.is_custom_any() {
            match target_stack_ind {
                Some(ind) => self.set_stack_val(ind, v)?,
                None => self.set_result_val(&v),
            }
            return Ok(false);
        }

        let params_num = self.stack_push_params([v.clone_root()])?;
        let params_start = self.state.stack.len() - params_num;

        let Some(entry) = self.lib_scope
            .get_method_entry_by_id(COPY_METHOD_ID, ParamSlice::Reversed(&self.state.stack[params_start..]))
        else {
            self.stack_pop_amount(params_num)?;
            match target_stack_ind {
                Some(ind) => self.set_stack_val(ind, v)?,
                None => self.set_result_val(&v),
            }
            return Ok(false);
        };

        let saved_result = if target_stack_ind.is_some() {
            Some(self.result_val())
        } else {
            None
        };

        let is_build_func = self.inner_call_bound_func(params_num, &entry, true, false, true, false)?;

        if is_build_func {
            if let Some(frame) = self.state.stack_frames.last_mut() {
                frame.copy_writeback_stack_ind = target_stack_ind;
                frame.restore_result_val = saved_result;
            }
            Ok(true)
        } else {
            if let Some(ind) = target_stack_ind {
                let copied = self.result_val();
                self.set_stack_val(ind, copied)?;
            }
            if let Some(prev) = saved_result {
                self.state.result_val = prev;
            }
            Ok(false)
        }
    }

    //
    pub fn run_build(&mut self, build:&BuildVal) -> Result<RunStatus,MachineError> {
        if self.state.error_state {
            debug_assert!(self.state.stack_frames.is_empty(), "error_state cannot be true while script frames are active");
            self.clear();
        }

        //
        self.state.stack_frames.push(StackFrame {
            ret_build: self.state.cur_build.clone(),
            ret_instr_ind: self.state.instr_pos,
            ret_instr_end: self.state.instr_end_pos,
            finish: true,
            stack_params_start: self.state.stack.len(),
            stack_params_num: 0,
            func_params_num: 0,
            info: FrameInfo::Main {build: build.clone(),},
            pop_params_num:0, //google says so
            ret_method_val: self.state.method_val.take(), //google
            copy_writeback_stack_ind: None, //google
            restore_result_val: None, //google

            env_stack_len: self.state.envs.len(),
        });

        //
        self.state.cur_build=Some(build.clone());
        self.state.instr_pos=0;
        self.state.instr_end_pos = build.main_instruct_len as usize;

        self.set_result_val(&Value::Nil);

        //
        // let res = (|| {
        //     let done=self.run()?;
        //     let result_val = self.result_val();
        //     self.stack_frame_pop()?;

        //     // Ok(result_val)
        //     Ok(if done {
        //         RunStatus::Finished(result_val)
        //     } else {
        //         RunStatus::Paused
        //     })
        // })();

        // //
        // if res.is_err() {
        //     self.state.error_state = true;
        // }

        // //
        // res

        match self.run() {
            Ok(true) => Ok(RunStatus::Finished(self.result_val())),
            Ok(false) => Ok(RunStatus::Paused),
            Err(e) => {
                self.state.error_state = true;
                Err(e)
            }
        }
    }

    pub fn call_value<I:AsRef<[Value]>>(&mut self,v:Value,params : I) -> Result<RunStatus,MachineError> {
        if self.state.error_state {
            debug_assert!(self.state.stack_frames.is_empty(), "error_state cannot be true while script frames are active");
            self.clear();
        }

        //
        debug_assert!(self.state.stack_frames.is_empty(),"cannot call call_value while stack frames are active");

        //
        let params_num=self.stack_push_params(params)?;

        //
        // let res: Result<Value, MachineError>  = (|| {
        //     // if self.inner_call_value(params_num, v, true, None,false)? {
        //     //     self.run()?;
        //     // }

        //     self.inner_call_value(params_num, v, true, None,false)?;
        //     self.run()?;

        //     Ok(self.result_val())
        // })();

        // //
        // if res.is_err() {
        //     self.state.error_state = true;
        // }

        // //
        // res

        //
        let res = (|| {
            //
            let params_start = self.state.stack.len() - params_num;
            for stack_ind in params_start..params_start + params_num {
                let v = self.copy_val_sync(self.get_stack_val(stack_ind)?)?;
                self.set_stack_val(stack_ind, v)?;
            }
            //
            self.inner_call_value(params_num, v, true, None, false,true)?;
            self.run()
        })();

        match res {
            Ok(true) => Ok(RunStatus::Finished(self.result_val())),
            Ok(false) => Ok(RunStatus::Paused),
            Err(e) => {
                self.state.error_state = true;
                Err(e)
            }
        }

    }

    //google
    pub fn resume(&mut self) -> Result<RunStatus, MachineError> {
        if self.state.error_state {
            return Err(MachineError::method("Cannot resume machine in error state"));
        }
        if self.state.stack_frames.is_empty() && self.state.cur_build.is_none() {
            return Ok(RunStatus::Finished(self.result_val()));
        }

        match self.run() {
            Ok(true) => Ok(RunStatus::Finished(self.result_val())),
            Ok(false) => Ok(RunStatus::Paused),
            Err(e) => {
                self.state.error_state = true;
                Err(e)
            }
        }
    }

    pub fn call_method<I:AsRef<[Value]>>(&mut self,name:&str,params : I) -> Result<RunStatus,MachineError> {
        // self.inner_call_method(name,params,true)

        //google
        if self.state.error_state {
            debug_assert!(
                self.state.stack_frames.is_empty(),
                "error_state cannot be true while script frames are active"
            );
            self.clear();
        }
        debug_assert!(self.state.stack_frames.is_empty());

        let params_num = self.stack_push_params(params)?;
        let params_start = self.state.stack.len() - params_num;

        let Some(entry) = self
            .lib_scope
            .get_method_entry_by_name(name, ParamSlice::Reversed(&self.state.stack[params_start..]))
        else {
            let param_types = self.get_stack_param_types(params_num);
            self.stack_pop_amount(params_num)?;
            self.state.error_state = true;
            return Err(MachineError::from_machine(self,MachineErrorType::MethodNotFound(name.to_string(), param_types),));
        };

        let res = (|| {
            //
            let params_start = self.state.stack.len() - params_num;
            for stack_ind in params_start..params_start + params_num {
                let v = self.copy_val_sync(self.get_stack_val(stack_ind)?)?;
                self.set_stack_val(stack_ind, v)?;
            }
            //
            if self.inner_call_bound_func(params_num, &entry, true, false, true, true)? {
                self.run()
            } else {
                Ok(true)
            }
        })();

        match res {
            Ok(true) => Ok(RunStatus::Finished(self.result_val())),
            Ok(false) => Ok(RunStatus::Paused),
            Err(e) => {
                if !self.state.stack_frames.is_empty() {
                    // Error occurred inside a BuildFunc frame; leave stack intact for print_stack_trace
                } else {
                    // Error occurred synchronously before frame push; clean up pushed params
                    let _ = self.stack_pop_amount(params_num);
                }
                self.state.error_state = true;
                Err(e)
            }
        }
    }

    //
    pub(super) fn inner_call_method<I:AsRef<[Value]>>(
        &mut self,name:&str,params : I,
        allow_build_func :bool,
    ) -> Result<Value,MachineError> {

        if self.state.error_state {
            debug_assert!(self.state.stack_frames.is_empty(), "error_state cannot be true while script frames are active");
            self.clear();
        }

        if allow_build_func {
            debug_assert!(self.state.stack_frames.is_empty());
        }

        //
        let params_num=self.stack_push_params(params)?;
        let params_start = self.state.stack.len() - params_num;

        //
        if let Some(entry) = self.lib_scope.get_method_entry_by_name(name, ParamSlice::Reversed(&self.state.stack[params_start..])) {
            // match self.inner_call_bound_func(params_num, &entry, true, false, allow_build_func, true) {
            //     Ok(true) => {
            //         debug_assert!(allow_build_func);
            //         if let Err(e)=self.run() {
            //             self.state.error_state = true;
            //             Err(e)
            //         } else {
            //             Ok(self.result_val())
            //         }
            //     }
            //     Ok(false) => {
            //         Ok(self.result_val())
            //     }
            //     Err(e) => {
            //         self.stack_pop_amount(params_num)?;
            //         Err(e)
            //     }
            // }

            //google
            let params_start = self.state.stack.len() - params_num;
            for stack_ind in params_start..params_start + params_num {
                let v = self.copy_val_sync(self.get_stack_val(stack_ind)?)?;
                self.set_stack_val(stack_ind, v)?;
            }

            //google
            match self.inner_call_bound_func(params_num, &entry, true, false, false, true) {
                Ok(false) => Ok(self.result_val()),
                Ok(true) => unreachable!("allow_build_func is false"),
                Err(e) => {
                    self.stack_pop_amount(params_num)?;
                    Err(e)
                }
            }
        } else {
            let param_types=self.get_stack_param_types(params_num);
            self.stack_pop_amount(params_num)?;
            Err(MachineError::from_machine(self, MachineErrorType::MethodNotFound(name.to_string(),param_types)))
        }
    }

    //
    // in step's CallMethod, CallResult
    // in call_value(), run_build()
    fn inner_call_value(&mut self, params_num:usize, v:Value, finish:bool,
        call_name: Option<StringVal>, //google says so
        // call_name_ind: Option<usize>,
        is_tail: bool, //google says so
        pop_params: bool,
    ) -> Result<(),MachineError> {

        //google
        let Value::Custom(custom) = &v else {
            return Err(MachineError::from_machine(self, MachineErrorType::ValueNotAFunc(v.type_string()), ));
        };

        //
        if !custom.is_type::<Closure>() { //google
            return Err(MachineError::from_machine(self,  MachineErrorType::ValueNotAFunc(v.type_string()) ));
        }

        //
        // let data=v.as_custom().data_clone::<Closure>()?;
        // let func_build=data.build.clone();
        // let func_ind=data.func_ind;
        // let captures_num = data.captures.len();

        // for x in data.captures.iter() {
        //     self.push_stack_val(x.clone_root())?;
        // }

        // //google
        // let (func_build, func_ind, env) = custom.with_data_ref_ext(|data: &Closure| {
        //     // for x in data.captures.iter() {
        //     //     self.push_stack_val(x.clone_root())?;
        //     // }

        //     // Ok::<_, MachineError>((data.build.clone(), data.func_ind, data.captures.len()))

        //     let env = match &data.env {
        //         Some(env_ref) => Some(
        //             env_ref.as_strong_arc().ok_or_else(|| MachineError::from_machine(self, MachineErrorType::GetUndefinedVar))?,
        //         ),
        //         None => None,
        //     };
        //     Ok::<_, MachineError>((data.build.clone(), data.func_ind, env))
        // }).map_err(|e| e.with_machine(self))?;
        let (func_build, func_ind, envs) = custom.with_data_ref_ext(|data: &Closure| {
            let envs = data
                .envs
                .iter()
                .map(|env_ref| {
                    env_ref.as_strong_arc().ok_or_else(|| MachineError::from_machine(self, MachineErrorType::GetUndefinedVar))
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok::<_, MachineError>((data.build.clone(), data.func_ind, envs))
        }).map_err(|e| e.with_machine(self))?;
        //
        self.inner_call_build_func(params_num,
            // captures_num,
            envs,
            func_build, func_ind, finish,pop_params,call_name, is_tail)?; //google says so

        //
        Ok(())
    }

    //

    //used by copy_val(), call_method(), try_call_method(), inner_call_vm_method_entry()
    fn inner_call_bound_func(&mut self,
        params_num : usize,
        entry: &MethodEntry<C>,
        pop_params:bool,
        is_tail:bool,
        allow_build_func :bool,
        finish:bool,
        // name: &str, //google says so
    ) -> Result<bool,MachineError> {
        // let name="";

        //handle params copy
        for (param_ind,arg) in entry.args_path.iter().enumerate() {
            if arg.is_custom_not_ref() {
                // let v=self.copy_val(self.stack_param_get(params_num, param_ind))?;
                let v=self.stack_param_get(params_num, param_ind);
                self.stack_param_set(params_num, param_ind, v);
            }
        }

        //
        let v=match &entry.method_type {
            MethodType::NonMut(bound_func)=>{
                bound_func(FuncContext::new(self,params_num))
                .map(|x|Some(x))
            }
            MethodType::Mut(bound_func) => {
                bound_func.try_lock()
                    .map_err(|_|MachineError::from_machine(self, MachineErrorType::FuncBorrowMutError))
                    .and_then(|mut bound_func|bound_func(FuncContext::new(self,params_num)))
                    .map(|x|Some(x))

            }
            MethodType::BuildFunc { build } if allow_build_func => {
                let name=Some(entry.name.clone());
                // self.inner_call_build_func(params_num, None, build.clone(), 0, finish,pop_params,name,is_tail,)?;
                self.inner_call_build_func(params_num, Vec::new(), build.clone(), 0, finish,pop_params,name,is_tail,)?;
                Ok(None)
            }
            MethodType::BuildFunc { .. } => {
                return Err(MachineError::from_machine(self,MachineErrorType::CannotCallBuildFuncFromBoundFunc(entry.name.to_string()),));
            }
        }.map_err(|e|e.with_machine(self))?;

        //
        if let Some(v)=&v {
            self.set_result_val(v);
        }

        //
        if self.result_val_ref().is_undefined() {
            return Err(MachineError::from_machine(self, MachineErrorType::MethodReturnedUndefined(entry.name.to_string()),));
        }

        //
        if pop_params {
            self.stack_pop_amount(params_num)?;
        }

        //
        // self.gc_scope.remove_norefs(); //hmm called already with set_result? and possibly on stack_pop_amount(params_num>0)

        //
        Ok(v.is_none())
    }

    //in inner_call_vm_method_entry(), inner_call_value()
    fn inner_call_build_func(&mut self,
        params_num:usize,
        // captures_num :usize,
        // env: Option<Arc<Env>>,
        envs: Vec<Arc<Env>>,
        build:BuildVal, func_ind:usize,finish:bool,
        pop_params: bool, //google says so
        call_name: Option<StringVal>, //google says so
        // call_name_ind: Option<usize>,
        is_tail: bool, //google says so
    ) -> Result<(),MachineError> {
        //
        // let call_name=call_name_ind.map(|call_name_ind|build.symbols[call_name_ind as usize].clone());
        // let stack_params_num=params_num+captures_num;
        let stack_params_num = params_num;
        let stack_params_start=self.state.stack.len()-stack_params_num; //todo error check?
        let func = build.functions.get(func_ind).unwrap();

        //copy params
        for stack_ind in stack_params_start..stack_params_start+stack_params_num {
            // let v=self.copy_val()?;
            let v=self.get_stack_val(stack_ind)?;
            self.set_stack_val(stack_ind, v)?;
        }

        //
        let func_params_num=func.params_num as usize;

        // fill missing params with nil
        let dif = func_params_num.saturating_sub(stack_params_num);

        if dif > 0 { //mine was stack_params_num < func.params_num
            //google
            if self.state.stack.len() + dif > self.state.stack_limit {
                return Err(MachineError::from_machine(self,MachineErrorType::StackLimitReached(self.state.stack.len() + dif),));
            }

            if dif == 1 {
                self.state.stack.insert(stack_params_start, Value::Nil);
            } else {
                self.state.stack.splice(stack_params_start..stack_params_start,std::iter::repeat_n(Value::Nil, dif),);
                // self.state.stack.splice(stack_params_start..stack_params_start,std::iter::repeat(Value::Nil).take(dif)); //mine
            }
        }
        //google says so
        // let pop_params_num = if pop_params {stack_params_num + dif} else {captures_num + dif};

        let new_stack_params_num = stack_params_num + dif;
        // let pop_params_num = if pop_params {new_stack_params_num} else {captures_num + dif};
        let pop_params_num = if pop_params {new_stack_params_num} else {dif};

        //
        // let new_stack_params_num = if stack_params_num < func_params_num {func_params_num} else {stack_params_num};

        //google says so
        let can_tail_reuse = is_tail && self.state.stack_frames.last().is_some_and(|f| if let FrameInfo::BuildFunc{..}=&f.info{true}else{false});

        //
        // // let frame_info=FrameInfo::BuildFunc {call_name,build: build.clone(),func_ind,captures_num,};
        // let has_env = env.is_some();
        // let frame_info=FrameInfo::BuildFunc {call_name,build: build.clone(),func_ind,has_env,};
        let envs_num = envs.len();
        let frame_info=FrameInfo::BuildFunc {call_name,build: build.clone(),func_ind,envs_num,};

        //
        if can_tail_reuse {
            let old_start = self.state.stack_frames.last().unwrap().stack_params_start;
            self.state.stack.drain(old_start..stack_params_start);

            self.gc_scope.remove_norefs();

            let frame = self.state.stack_frames.last_mut().unwrap();
            frame.stack_params_num = new_stack_params_num;
            frame.func_params_num = func_params_num;
            frame.pop_params_num = pop_params_num;
            frame.info = frame_info;

            self.state.method_val = None;

            //
            let base_env_len = frame.env_stack_len;
            // Truncate the caller's active Envs BEFORE pushing the tail-callee's Env
            self.state.envs.truncate(base_env_len);
            // if let Some(env_arc) = env {
            //     self.state.envs.push(env_arc);
            // }
            self.state.envs.extend(envs);
        } else {
            let env_stack_len = self.state.envs.len();

            // if let Some(env_arc) = env {
            //     self.state.envs.push(env_arc);
            // }
            self.state.envs.extend(envs);

            self.state.stack_frames.push(StackFrame {
                ret_build: self.state.cur_build.clone(),
                ret_instr_ind: self.state.instr_pos + (if finish { 0 } else { 1 }),
                ret_instr_end: self.state.instr_end_pos,
                stack_params_num: new_stack_params_num,
                finish,
                stack_params_start,
                func_params_num,
                info: frame_info,
                // pop_params_num:if pop_params { params_num } else { 0 },
                pop_params_num,

                ret_method_val: self.state.method_val.take(),
                copy_writeback_stack_ind: None,
                restore_result_val: None,

                // env_stack_len: self.state.envs.len(),
                env_stack_len,
            });
        }

        //
        self.state.cur_build=Some(build.clone());
        self.state.instr_pos=func.instruct_start_pos as usize;
        self.state.instr_end_pos= (func.instruct_start_pos+func.instruct_len) as usize;//self.get_instr_end_ind();

        //
        Ok(())
    }

    //


    fn format_func_name(def_name: Option<&StringVal>, call_name: Option<&StringVal>) -> String {
        match (def_name, call_name) {
            (Some(def), Some(call)) if def != call => {
                format!("{} [{}]", call, def) // e.g. "def [abc]"
            }
            (Some(def), _) => def.to_string(),             // e.g. "abc"
            (None, Some(call)) => format!("{} [<anonymous>]", call), // e.g. "def [<anonymous>]"
            (None, None) => "<anonymous>".to_string(),
        }
    }
    pub fn print_stack(&self) {
        //google says so
        eprintln!("Stack:");
        for (i, x) in self.state.stack.iter().enumerate().rev() {
            let j = self.state.stack.len() - i - 1;
            eprintln!("\t{j}: {x:?}");
        }
    }

    pub fn print_stack_trace(&self, show_src:bool,) {
        //google says so
        eprintln!("Stack Trace:");

        let mut active_build = self.state.cur_build.as_ref();
        let mut active_instr_pos = self.state.instr_pos;

        for (_i, frame) in self.state.stack_frames.iter().rev().enumerate() {
            let frame_build = active_build;
            let frame_instr_pos = active_instr_pos;

            active_build = frame.ret_build.as_ref();
            active_instr_pos = frame.ret_instr_ind.saturating_sub(1);

            // if skip_first && i == 0 {
            //     continue;
            // }

            let loc = frame_build.and_then(|b| b.instr_loc(frame_instr_pos));

            match &frame.info {
                FrameInfo::BuildFunc {
                    call_name,
                    build,
                    func_ind,
                    // captures_num,
                    // has_env,
                    envs_num,

                } => {
                    let def_name = build.functions.get(*func_ind)
                        .and_then(|f| f.name_ind).and_then(|i| build.symbol(i as usize));
                    let func_display = Self::format_func_name(def_name, call_name.as_ref());

                    let end = frame.stack_params_start + frame.stack_params_num;
                    // let split = end.saturating_sub(*captures_num);

                    // // User parameters sit in reverse push order at [stack_params_start .. split]
                    // let params = self.state.stack[frame.stack_params_start..split]
                    //     .iter()
                    //     .rev()
                    //     .map(|v| v.type_string())
                    //     .collect::<Vec<_>>()
                    //     .join(", ");

                    // User parameters sit in reverse push order at [stack_params_start .. split]
                    let params = self.state.stack[frame.stack_params_start..end].iter().rev()
                        .map(|v| v.type_string())
                        .collect::<Vec<_>>().join(", ");

                    // let env_tag = if *has_env { "[env]" } else { "" };
                    let env_tag = if *envs_num > 0 { "[env]" } else { "" };

                    // // Captured variables sit in reverse push order at [split .. end]
                    // let captures = if *captures_num == 0 {
                    //     String::new()
                    // } else {
                    //     let cap_str = self.state.stack[split..end]
                    //         .iter()
                    //         .rev()
                    //         .map(|v| v.type_string())
                    //         .collect::<Vec<_>>()
                    //         .join(", ");
                    //     format!("[{cap_str}]")
                    // };

                    let path = build
                        .path
                        .as_ref()
                        .map(|x| x.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "_".to_string());

                    let (instr_rel_ind, instr_rel_len) = build
                        .functions
                        .get(*func_ind)
                        .map(|f| (frame_instr_pos.saturating_sub(f.instruct_start_pos as usize), f.instruct_len))
                        .unwrap_or((frame_instr_pos, build.instructions.len() as InstrPos));

                    // let loc = build.instr_locs.get(&(frame_instr_pos as InstrPos)).copied();


                    eprint!(
                        "\tBuildFunc({path:?},{func_ind},{instr_rel_ind}/{instr_rel_len}) :: {func_display}({params}){env_tag}" //{captures}
                    );

                    if let Some(loc) = loc {
                        eprint!(", at {loc}");
                    }
                    eprintln!();

                    if show_src {
                        if let (Some(src), Some(loc)) = (build.src.as_ref(), loc) {
                            eprintln!("{}", error_line_src(src, loc));
                        }
                    }
                }

                FrameInfo::Include { build } => {
                    let path = build
                        .path
                        .as_ref()
                        .map(|x| x.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "_".to_string());
                    // let loc = build.instr_locs.get( &(frame_instr_pos as InstrPos)).copied();

                    eprint!(
                        "\tInclude({path:?},{}/{})",
                        frame_instr_pos, build.main_instruct_len
                    );

                    if let Some(loc) = loc {
                        eprint!(", at {loc}");
                    }
                    eprintln!();

                    if show_src {
                        if let (Some(src), Some(loc)) = (&build.src, loc) {
                            eprintln!("{}", error_line_src(src, loc));
                        }
                    }
                }
                FrameInfo::Main { build } => {
                    let b = frame_build.unwrap_or(build);
                    let path = b.path.as_ref().map(|x| x.to_string_lossy().into_owned());
                    // let loc = b.instr_locs.get( &(frame_instr_pos as InstrPos)).copied();

                    eprint!("\tMain({path:?},{}/{})", frame_instr_pos, b.main_instruct_len);

                    if let Some(loc) = loc {
                        eprint!(", at {loc}");
                    }
                    eprintln!();

                    if show_src {
                        if let (Some(src), Some(loc)) = (&build.src, loc) {
                            eprintln!("{}", error_line_src(src, loc));
                        }
                    }
                }
            }
        }
    }
    #[inline]
    fn get_cached_method(
        &mut self,
        symbol_ind: usize,
        params_num: usize,
    ) -> Option<&'a MethodEntry<C>> {
        let params_start = self.state.stack.len() - params_num;
        self.method_cache.get(
            self.lib_scope,
            self.state.cur_build.as_ref().unwrap(),
            self.state.instr_pos,
            symbol_ind,
            &self.state.stack[params_start..],
        )
    }

    //google
    fn copy_val_sync(&mut self, v: Value) -> Result<Value, MachineError> {
        if !v.is_custom_any() {
            return Ok(v);
        }

        let params_num = self.stack_push_params([v.clone_root()])?;
        let params_start = self.state.stack.len() - params_num;

        if let Some(entry) = self
            .lib_scope
            .get_method_entry_by_id(COPY_METHOD_ID, ParamSlice::Reversed(&self.state.stack[params_start..]))
        {
            // allow_build_func = false ensures synchronous execution
            self.inner_call_bound_func(params_num, &entry, true, false, false, true)?;
            Ok(self.result_val())
        } else {
            self.stack_pop_amount(params_num)?;
            Ok(v)
        }
    }

}


