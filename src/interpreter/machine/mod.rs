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

mod inline_cache_slot;
mod stack_frame;

pub use inline_cache_slot::*;
pub use stack_frame::*;

use std::collections::HashMap;
use std::path::Path;
use std::path::PathBuf;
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



pub struct Machine<'a,C:CoreType> { //,'b
    cur_build : Option<BuildT>,
    instr_pos : usize,
    instr_end_pos : usize,
    result_val : Value,
    stack : Vec<Value>,
    stack_frames : Vec<StackFrame>,
    error_state:bool,
    gc_scope : &'a mut GcScope,
    lib_scope : &'a LibScope<C>,
    includer : Option<Box<dyn FnMut(&Path) -> Option<BuildT> + 'a>>, //can use lifetime a for some reason?
    const_scope:HashMap<&'a str,Value>,
    core_val:  C::Core<'a>, //google says so
    stack_limit:usize,
    build_method_ids: HashMap<usize, Vec<Option<usize>>>, // Per-Build symbol map (build.symbols[method_ind] -> lib_scope method_id)
    inline_cache: Vec<InlineCacheSlot<C>>, // Monomorphic inline method cache keyed by (build_ptr, instr_pos)
}

//google says so
impl<'a> Machine<'a, ()> {
    pub fn new_simple(gc_scope: &'a mut GcScope, lib_scope: &'a LibScope<()>) -> Self {
        Self::new(gc_scope, lib_scope, ())
    }
}

//
impl<'a,C:CoreType> Machine<'a,C> {
    pub fn new (
        gc_scope : &'a mut GcScope,
        lib_scope : &'a LibScope<C>,
        core_val: C::Core<'a>, //google says so
    ) -> Self
    {

        Self {
            instr_pos : 0,
            instr_end_pos : 0, //build.main_instruct_len,
            cur_build: None, //Some(build.clone()),
            result_val : Value::Nil,
            stack : Vec::new(),
            stack_frames : Vec::new(),
            error_state:false,
            gc_scope,
            lib_scope,
            includer : None, //Box::new(include_resolver),
            const_scope:HashMap::new(),
            core_val,
            stack_limit:1024,
            build_method_ids: HashMap::new(),
            inline_cache: vec![InlineCacheSlot::default(); INLINE_CACHE_SIZE],
        }
    }

    pub fn clear(&mut self) {
        self.cur_build=None;
        self.instr_pos=0;
        self.instr_end_pos=0;

        self.set_result_val(Value::Nil);

        self.stack.clear();
        self.stack_frames.clear();

        self.error_state=false;

        // self.debugger.clear();
    }

    //google says so
    pub fn core(&self) -> &C::Core<'a> {
        &self.core_val
    }

    //google says so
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

    pub fn constant_get(&self,n:&str) -> Option<Value> {
        self.const_scope.get(n).map(|x|x.clone_root()).or_else(||self.lib_scope.get_constant(n))
    }

    pub fn set_includer<F:FnMut(&Path) -> Option<BuildT> + 'a>(&mut self,f:F) {
        self.includer=Some(Box::new(f));
    }
    pub fn gc_scope(&mut self)->&mut GcScope {
        self.gc_scope
    }
    pub fn cur_build(&self) -> Option<BuildT> {
        self.cur_build.clone()
    }


    pub fn instr_pos(&self) -> usize {
        self.instr_pos
    }
    pub fn instr_end_pos(&self) -> usize {
        self.instr_end_pos
    }
    pub fn stack(&self) -> &Vec<Value> {
        &self.stack
    }

    pub fn stack_frames(&self) -> &Vec<StackFrame> {
        &self.stack_frames
    }
    pub fn result_val(&self) -> Value {
        self.result_val.clone_root()
    }

    fn set_result_val(&mut self, v:Value) {
        self.result_val=v.clone_root();
        // self.gc_scope.remove_norefs();
    }
    fn stack_frame_pop(&mut self) -> Result<bool,MachineError> {
        if let Some(stack_frame)=self.stack_frames.pop() {
            // self.debugger.pop_frame();
            self.cur_build=stack_frame.ret_build;
            self.instr_pos=stack_frame.ret_instr_ind;
            // self.debugger.move_instr_pos(self.instr_pos);
            self.instr_end_pos=stack_frame.ret_instr_end;

            // //google says so
            // let pop_amount = if stack_frame.pop_params {
            //     stack_frame.stack_params_num
            // } else if let FrameInfo::BuildFunc { captures_num, .. } = &stack_frame.info {
            //     // *captures_num
            //     *captures_num + stack_frame.func_params_num.saturating_sub(stack_frame.stack_params_num)
            // } else {
            //     0
            // };

            // //google says so
            // if pop_amount > 0 {
            //     self.stack_pop_amount(pop_amount)?;
            // }

            //google says so
            if stack_frame.pop_params_num > 0 {
                self.stack_pop_amount(stack_frame.pop_params_num)?;
            }


            //google says so (commented)
            // if stack_frame.stack_params_num>0 { //what is stack_params_num?
            //     self.stack_pop_amount(stack_frame.stack_params_num)?; //+captures_num
            // }

            //google says so
            if let FrameInfo::BuildFunc {def_name,call_name,..} = &stack_frame.info {
                if self.result_val.is_undefined() {
                    let name = call_name
                        .as_ref()
                        .or(def_name.as_ref())
                        .map(|s| s.to_string())
                        // .unwrap_or_else(|| "<anonymous>".to_string())
                        ;
                    return Err(MachineError::from_machine(self, MachineErrorType::FuncReturnedUndefined(name),));
                }
            }

            //

            Ok(stack_frame.finish)
        } else {
            Ok(true)
        }
    }

    fn stack_pop_amount(&mut self,amount:usize) -> Result<(),MachineError> {
        let stack_len = self.stack.len();

        if amount > stack_len {
            Err(MachineError::from_machine(self,  MachineErrorType::InvalidStackAccess(amount )))
        } else if amount==0 {
            Ok(())
        } else {
            self.stack.truncate(stack_len-amount);
            // self.gc_scope.remove_norefs();
            Ok(())
        }
    }

    pub fn get_stack_val(&self,stack_ind:usize) -> Result<Value,MachineError> {
        let stack_len = self.stack.len();

        if stack_ind >= stack_len {
            return Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(stack_ind-stack_len) ));
        }

        Ok(self.stack.get(stack_ind).unwrap().clone_root())
    }

    fn set_stack_val(&mut self,stack_ind:usize, v:Value) -> Result<(),MachineError> {
        let stack_len = self.stack.len();

        if stack_ind >= stack_len {
            return Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(stack_ind-stack_len) ));
        }

        *self.stack.get_mut(stack_ind).unwrap()=v.clone_root();
        // self.gc_scope.remove_norefs();
        Ok(())
    }

    fn set_stack_offset_val(&mut self,stack_offset_ind:usize, v:Value) -> Result<(),MachineError> {
        let stack_len = self.stack.len();

        if stack_offset_ind >= stack_len {
            return Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(stack_offset_ind) ));
        }

        let stack_ind=stack_len - stack_offset_ind - 1;
        *self.stack.get_mut(stack_ind).unwrap()=v.clone_root();

        // self.gc_scope.remove_norefs();
        Ok(())
    }

    fn push_stack_val(&mut self,v:Value) -> Result<(),MachineError> {
        if v.is_void() { //not necessary?
            return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
        }

        if self.stack.len()+1>self.stack_limit{
            return Err(MachineError::from_machine(self, MachineErrorType::StackLimitReached(self.stack.len()+1)));
        }

        self.stack.push(v.clone_root());
        Ok(())
    }

    fn get_stack_offset_value(&self,stack_offset_ind:usize) -> Result<Value,MachineError> {
        let stack_len = self.stack.len();

        if stack_offset_ind < stack_len {
            let stack_ind=stack_len - stack_offset_ind - 1;

            Ok(self.stack.get(stack_ind).unwrap().clone_root())
        } else {
            Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(stack_offset_ind) ))
        }
    }

    fn stack_params_iter(&self, params_num : usize) -> impl DoubleEndedIterator<Item=&Value> {
        // println!("=== {} {}",self.stack.len(),params_num);
        let params_start = self.stack.len()-params_num;
        self.stack[params_start..].iter().rev()
    }

    fn get_stack_param_types(&self,params_num : usize) -> Vec<String> {
        self.stack[self.stack.len() - params_num .. self.stack.len()].iter().rev().map(|x|x.type_string()).collect()
    }

    fn stack_param_get(&self, params_num : usize, param_ind : usize) -> Value { //used by bound funcs (rust funcs)
        let params_start = self.stack.len()-params_num;
        let stack_ind = params_start + params_num - param_ind - 1;
        self.stack.get(stack_ind).unwrap().clone_root()
    }
    fn stack_param_set(&mut self, params_num : usize, param_ind : usize, value:Value) { //used by bound funcs (rust funcs)
        let params_start = self.stack.len()-params_num;
        let stack_ind = params_start + params_num - param_ind - 1;
        self.set_stack_val(stack_ind, value).unwrap();
    }

    fn stack_push_params<I:AsRef<[Value]>>(&mut self,params : I) -> Result<usize,MachineError> {
        let params=params.as_ref().to_vec();
        let params_num=params.len();

        if params.iter().any(|v| v.is_void()) {
            return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
        }

        if self.stack.len()+params_num>self.stack_limit{
            return Err(MachineError::from_machine(self, MachineErrorType::StackLimitReached(self.stack.len()+params_num)));
        }

        self.stack.extend(params.into_iter().rev());
        Ok(params_num)
    }

    //
    fn stack_swap(&mut self) -> Result<(),MachineError> {
        let stack_len = self.stack.len();
        if stack_len<2 {return Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(2) ));}
        self.stack.swap(stack_len-1, stack_len-2);
        Ok(())
    }

    fn stack_rot_right(&mut self) -> Result<(),MachineError> {
        let stack_len = self.stack.len();
        if stack_len<3 {return Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(3) ));}
        self.stack[stack_len-3 ..].rotate_right(1);
        Ok(())
    }

    fn stack_rot_left(&mut self) -> Result<(),MachineError> {
        let stack_len = self.stack.len();
        if stack_len<3 {return Err(MachineError::from_machine(self, MachineErrorType::InvalidStackAccess(3) ));}
        self.stack[stack_len-3 ..].rotate_left(1);
        Ok(())
    }

    //
    fn run(&mut self) -> Result<(),MachineError> {
        loop {
            //
            if self.instr_pos>self.instr_end_pos {
                panic!("scriptlang, machine, instr ind ({}) incremented past end ({})",self.instr_pos,self.instr_end_pos);
            }

            //
            if self.instr_pos == self.instr_end_pos {
                if self.stack_frame_pop()?  { //at end of program
                    break;
                }
            } else { //if self.instr_ind <= self.instr_end
                self.step()?;
            }
        }

        Ok(())
    }

    fn step(&mut self) -> Result<(),MachineError> {
        match &self.cur_build.as_ref().unwrap().instructions[self.instr_pos] {
            Instruction::Jmp{cond,instr_pos,  } => {
                let instr_pos=*instr_pos as usize;
                let instr_len=self.cur_build.as_ref().unwrap().instructions.len();

                if instr_pos > instr_len {
                    return Err(MachineError::from_machine(self, MachineErrorType::JmpErr(instr_pos)));
                }

                let b= match cond {
                    JmpCond::None => true,
                    JmpCond::True => self.result_val().as_bool(),
                    JmpCond::False => !self.result_val().as_bool(),
                    JmpCond::Undefined => self.result_val().is_undefined(),
                    JmpCond::NotUndefined => !self.result_val().is_undefined(),
                    JmpCond::Nil => self.result_val().is_nil(),
                    JmpCond::NotNil => !self.result_val().is_nil(),
                };

                if b {
                    self.instr_pos=instr_pos;
                    return Ok(());
                }
            }
            Instruction::ResultUndefined => {
                self.set_result_val(Value::Undefined);
            }
            Instruction::ResultBool(v)  => {
                self.set_result_val(Value::Bool(*v));
            }
            Instruction::ResultInt(v)  => {
                self.set_result_val(Value::Int(*v));
            }
            Instruction::ResultFloat(v)  => {
                self.set_result_val(Value::Float(*v));
            }
            Instruction::ResultVoid => {
                self.set_result_val(Value::Void);
            }
            Instruction::ResultNil => {
                self.set_result_val(Value::Nil);
            }
            Instruction::ResultSymbol(symbol_ind)  => {
                let symbol_ind=*symbol_ind;
                let symbol = self.cur_build.as_ref().unwrap().symbols[symbol_ind as usize].clone();

                self.set_result_val(Value::String(symbol));
            }
            Instruction::ResultVararg => {
                self.set_result_val(Value::custom_unmanaged(Vararg));
            }

            &Instruction::ResultFunc{ lambda_ind:func_ind, captures_num } => {
                let func_ind=func_ind as usize;
                let captures_num=captures_num as usize;
                let captures=self.stack_params_iter(captures_num).rev().map(|capture|capture.clone_leaf()).collect::<Vec<_>>();
                self.stack_pop_amount(captures_num)?;
                let closure=Closure{ captures, build: self.cur_build.clone().unwrap(), func_ind, };

                if captures_num==0 {
                    self.set_result_val(Value::custom_unmanaged(closure));
                } else {
                    let v=Value::custom_managed(closure, self.gc_scope);
                    self.set_result_val(v);
                }
            }
            Instruction::StackPush => {
                let v=self.result_val();
                self.push_stack_val(v)?;
            }
            Instruction::StackDup => {
                let v = self.get_stack_offset_value(0)?;
                self.push_stack_val(v.clone_root())?;
                // self.debugger.set_stack_from_last(); //what does this do?
            }
            Instruction::StackLocals(amount) => {
                for _ in 0..(*amount) {
                    self.push_stack_val(Value::Undefined)?; //have Value::Undefined ?
                }
            }
            Instruction::StackPop(amount) => {
                let amount=*amount as usize;
                self.stack_pop_amount(amount)?;
                self.gc_scope.remove_norefs();
            }
            Instruction::StackSwap => {
                self.stack_swap()?;
            }
            Instruction::StackRotRight => {
                self.stack_rot_right()?;
            }
            Instruction::StackRotLeft => {
                self.stack_rot_left()?;
            }
            Instruction::SetStackVar{ stack_offset, allow_void } => {
                let stack_offset=*stack_offset as usize;
                let result_val=self.result_val();

                if !*allow_void && result_val.is_void() {
                    return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
                }

                //should be cloning result_val as root?
                let v=if result_val.is_void() {
                    result_val.clone_root() //don't copy
                } else {
                    self.copy_val(result_val.clone_root())?.clone_root() //should be root, since on stack
                };

                //so if copy returns void, then error, but if result val was void, and allow void, then ok
                if v.is_void() && !result_val.is_void()  {
                    return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
                }

                self.set_stack_offset_val(stack_offset, v)?;
            }
            Instruction::GetStackVar{ stack_offset, allow_undefined } => {
                let stack_offset=*stack_offset as usize;
                let v = self.get_stack_offset_value(stack_offset)?;

                if !allow_undefined && v.is_undefined() {
                    return Err(MachineError::from_machine(self, MachineErrorType::GetUndefinedVar));
                }

                self.set_result_val(v.clone_root());
            }
            Instruction::MakeStackVarRef{ stack_offset} //()
            => {
                let stack_offset=*stack_offset as usize;
                let v = self.copy_val(self.get_stack_offset_value(stack_offset)?)?.clone_leaf(); //why copy?
                let v2=Value::custom_managed_mut(v, self.gc_scope);
                self.set_stack_offset_val(stack_offset, v2)?;
            }
            &Instruction::SetStackVarDeref{ stack_offset, init, allow_void } => {
                let stack_offset=stack_offset as usize;
                let result_val=self.result_val();

                //
                if !allow_void && result_val.is_void() {
                    return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
                }

                //
                let to_val=self.copy_val(result_val.clone_leaf())?; //why copy ? because sets always copy?

                if to_val.is_void() && !result_val.is_void()  {
                    return Err(MachineError::from_machine(self, MachineErrorType::VoidNotExpr));
                }

                //
                let custom=self.get_stack_offset_value(stack_offset)?.as_custom();

                custom.with_data_mut_ext(|data:&mut Value|{
                    if !init && data.is_undefined() {
                        Err(MachineError::from_machine(self, MachineErrorType::SetUndefinedVar ))
                    } else {
                        *data=to_val;
                        Ok(())
                    }
                })?;
            }
            &Instruction::GetStackVarDeref{ stack_offset, allow_undefined } => {
                let stack_offset=stack_offset as usize;
                let custom=self.get_stack_offset_value(stack_offset)?.as_custom();

                custom.with_data_ref_ext(|data:& Value|{
                    if !allow_undefined && data.is_undefined() {
                        return Err(MachineError::from_machine(self, MachineErrorType::GetUndefinedVar ));
                    }

                    // let v=self.copy_val(data.clone_leaf())?; //leaf, to skip incr root count //why copy?
                    let v=data.clone_leaf();
                    self.set_result_val(v);
                    Ok(())
                })?;
            }


            Instruction::GetConst{
                // name:symbol,
                symbol_ind,
            } //(symbol, )
            => { //get_global
                // if let Some(v)=self.inner_global_get(symbol.as_str(),*get_global)? {
                //     self.set_result_val(v);
                // } else
                let cur_build = self.cur_build.as_ref().unwrap();
                let symbol=&cur_build.symbols[*symbol_ind as usize];
                if let Some(v)=self.constant_get(symbol.as_str()) {
                    self.set_result_val(v);
                } else {
                    return Err(MachineError::from_machine(self, MachineErrorType::GlobalOrConstNotFound(symbol.to_string()) ));
                }
            }

            Instruction::Include(include_ind) => {
                //todo check circular includes
                //todo have limit option for updir eg ../../
                //todo don't allow absolute paths? or limit it

                // let include_path = self.cur_build.as_ref().unwrap().includes.get(*include_ind).unwrap();
                let include_path=include_ind.clone();

                let mut path=self.cur_build.as_ref().unwrap().path.clone().unwrap_or(PathBuf::new());
                path.pop();
                path.push(include_path.as_path());

                //google says so
                {
                    let norm_target = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());

                    let is_current = self
                        .cur_build
                        .as_ref()
                        .and_then(|b| b.path.as_ref())
                        .is_some_and(|p| std::fs::canonicalize(p).unwrap_or_else(|_| p.clone()) == norm_target);

                    let is_in_frames = self.stack_frames.iter().any(|frame| {
                        let frame_build = match &frame.info {
                            FrameInfo::Include { build } | FrameInfo::Main { build } => Some(build),
                            FrameInfo::BuildFunc { .. } => None,
                        };
                        frame_build
                            .and_then(|b| b.path.as_ref())
                            .is_some_and(|p| std::fs::canonicalize(p).unwrap_or_else(|_| p.clone()) == norm_target)
                    });

                    if is_current || is_in_frames {
                        return Err(MachineError::from_machine(
                            self,
                            MachineErrorType::CircularInclude(Arc::new(path)),
                        ));
                    }
                }

                //
                let Some(include_build) = self.includer.as_mut().and_then(|x|x(path.as_path())) else {
                    return Err(MachineError::from_machine(self, MachineErrorType::IncludeResolveError(include_path.clone()) ));
                };

                //
                self.stack_frames.push(StackFrame {
                    ret_build : self.cur_build.clone(),
                    ret_instr_ind: self.instr_pos+1,
                    ret_instr_end : self.instr_end_pos,
                    stack_params_num : 0,
                    finish : false,
                    stack_params_start:self.stack.len(),
                    func_params_num :0,
                    info: FrameInfo::Include {build: include_build.clone(),},
                    pop_params_num:0, //google says so

                });

                self.cur_build=Some(include_build.clone());
                self.instr_pos=0;
                self.instr_end_pos=include_build.main_instruct_len as usize;//self.get_instr_end_ind();

                self.set_result_val(Value::Void);

                return Ok(());//continue;
            }

            //google says so
            &Instruction::CallMethod {
                // name: symbol,
                // method_ind,
                params_num,
                const_fallback,
                is_tail,
                is_try,
                symbol_ind,
            } => {

                let symbol_ind = symbol_ind as usize;
                let params_num = params_num as usize;
                // let method_ind = *method_ind;

                // 1. Fast path: inline-cached method lookup
                if let Some(entry) = self.get_cached_method_entry(self.instr_pos, symbol_ind, params_num) {
                    let symbol=self.cur_build.as_ref().unwrap().symbols[symbol_ind].clone();
                    if self.inner_call_vm_method_entry(params_num, &entry, !is_try, symbol_ind,symbol, is_tail)? {
                        return Ok(());
                    }
                // 2. Fallback: global/lib constant lookup (for unqualified calls)
                } else if const_fallback {
                    let symbol=&self.cur_build.as_ref().unwrap().symbols[symbol_ind];

                    if let Some(v) = self.constant_get(symbol.as_str()) {
                        if self.inner_call_value(params_num, v, false, Some(symbol.clone()), is_tail)? {
                            return Ok(());
                        }
                    } else if is_try {
                        self.set_result_val(Value::Undefined);
                    } else {
                        let param_types = self.get_stack_param_types(params_num);
                        return Err(MachineError::from_machine(
                            self,
                            MachineErrorType::GlobalFuncOrMethodNotFound(symbol.to_string(), param_types),
                        ));
                    }
                // 3. Try-call miss: leave params on stack and set result_val = Undefined
                } else if is_try {
                    self.set_result_val(Value::Undefined);
                // 4. Required method miss
                } else {
                    let symbol=&self.cur_build.as_ref().unwrap().symbols[symbol_ind];
                    let param_types = self.get_stack_param_types(params_num);
                    return Err(MachineError::from_machine(
                        self,
                        MachineErrorType::MethodNotFound(symbol.to_string(), param_types),
                    ));
                }
            }

            Instruction::CallResult{
                params_num,
                // call_name,
                is_tail,
                call_name_ind,
            } //(params_num,call_name)
            => {

                let call_name = call_name_ind.map(|ind| {
                    self.cur_build.as_ref().unwrap().symbols[ind as usize].clone()
                });

                let params_num=*params_num as usize;
                let is_tail=*is_tail;

                let v = self.result_val();

                // if self.inner_call_value(params_num,v,false, call_name.clone())?
                if self.inner_call_value(params_num,v,false, call_name, is_tail)? //google says so
                {
                    return Ok(()); //continue;
                }
            }
        }

        self.instr_pos+=1;
        // self.debugger.move_instr_pos(self.instr_pos);

        Ok(())
    }

    pub fn run_build(&mut self, build:&BuildT) -> Result<Value,MachineError> {
        if self.error_state { self.clear(); }

        //
        self.stack_frames.push(StackFrame {
            ret_build: self.cur_build.clone(),
            ret_instr_ind: self.instr_pos,
            ret_instr_end: self.instr_end_pos,
            finish: true,
            stack_params_start: self.stack.len(),
            stack_params_num: 0,
            func_params_num: 0,
            info: FrameInfo::Main {build: build.clone(),},
            pop_params_num:0, //google says so
        });

        //
        self.cur_build=Some(build.clone());
        self.instr_pos=0;
        self.instr_end_pos = build.main_instruct_len as usize;

        self.set_result_val(Value::Nil);
        self.run()?;
        let result_val= self.copy_val(self.result_val())?;
        self.stack_frame_pop()?;

        Ok(result_val)
    }


    //

    fn copy_val(&mut self, v:Value) -> Result<Value,MachineError> {
        if !v.is_custom_any() {return Ok(v);} //should only use copy on customs?

        // Ok(self.inner_try_call_method_wparams("copy", vec![v.clone_root()])?.unwrap_or(v))

        //google says so
        let params_num = self.stack_push_params([v.clone_root()])?;
        if let Some(entry) = self.get_method_entry_by_id(COPY_METHOD_ID, params_num) {
            self.inner_call_bound_func(params_num, &entry, true, "copy")?;
            Ok(self.result_val())
        } else {
            self.stack_pop_amount(params_num)?;
            Ok(v)
        }
    }

    //

    pub fn call_method<I:AsRef<[Value]>>(&mut self,name:&str,params : I) -> Result<Value,MachineError> {
        if self.error_state {
            self.clear();
        }

        //
        let params_num=self.stack_push_params(params)?;

        //
        if let Some(entry) = self.get_method_entry_by_name(name, params_num) {//google says so
            self.inner_call_bound_func(params_num, &entry, true, name)?; //google says so
            Ok(self.result_val())
        } else {
            let param_types=self.get_stack_param_types(params_num);
            Err(MachineError::from_machine(self, MachineErrorType::MethodNotFound(name.to_string(),param_types)))
        }
    }

    pub fn try_call_method<I:AsRef<[Value]>>(&mut self,name:&str,params : I) -> Result<Option<Value>,MachineError> {
        if self.error_state { self.clear(); }
        Ok(self.inner_try_call_method_wparams(name,params)?.map(|x|x.clone_leaf()))
    }

    pub fn call_value<I:AsRef<[Value]>>(&mut self,v:Value,params : I) -> Result<Value,MachineError> {
        if self.error_state { self.clear(); }

        let params_num=self.stack_push_params(params)?;

        if self.inner_call_value(params_num, v, true, None,false)? {
            self.run()?;
        }

        Ok(self.result_val())
    }

    //

    fn inner_try_call_method_wparams<I:AsRef<[Value]>>(&mut self,name:&str,params : I) -> Result<Option<Value>,MachineError> {
        //
        let params_num=self.stack_push_params(params)?;

        let r=self.inner_try_call_method(name,params_num)?;

        if r.is_none() {
            self.stack_pop_amount(params_num)?;
        }

        Ok(r)
    }

    fn inner_try_call_method(&mut self,name:&str,params_num : usize) -> Result<Option<Value>,MachineError> {

        // // if let Some(x)=self.lib_scope.get_method(name,params.into_iter(),self.var_scope)
        // if let Some(x)=
        //     self.get_method(name, params_num)


        // {
        //     let symbol = StringVal::new(name);
        //     // self.debugger.add_func_name(&symbol.as_str());
        //     self.inner_call_bound_func(params_num, x,true,symbol.as_str())?; //
        //     Ok(Some(self.result_val()))
        // } else {
        //     Ok(None)
        // }



        //google says so
        if let Some(entry) = self.get_method_entry_by_name(name, params_num) {
            self.inner_call_bound_func(params_num, &entry, true, name)?;
            Ok(Some(self.result_val()))
        } else {
            Ok(None)
        }
    }

    //


    fn inner_call_bound_func(&mut self, params_num : usize,
        bound_func: &MethodEntry<C>, //google says so
        pop_params:bool,
        name: &str, //google says so
    ) -> Result<(),MachineError> {

        //
        for (param_ind,arg) in bound_func.args_path.iter().enumerate() {
            if arg.is_custom_not_ref() {
                let v=self.copy_val(self.stack_param_get(params_num, param_ind))?;
                self.stack_param_set(params_num, param_ind, v);
            }
        }

        //
        let v=match &bound_func.method_type {
            MethodType::NonMut(x)=>{
                x(FuncContext::new(self,params_num))
            }
            MethodType::Mut(x) => {
                if let Ok(mut x)=x.try_lock() {
                    x(FuncContext::new(self,params_num))
                } else {
                    Err(MachineError::from_machine(self, MachineErrorType::FuncBorrowMutError))
                }
            }
            MethodType::BuildFunc { .. } => {
                return Err(MachineError::from_machine(self,MachineErrorType::CannotCallBuildFuncFromBoundFunc(name.to_string()),));
            }
        };

        match v {
            Ok(v)=>{
                if v.is_undefined() {
                    return Err(MachineError::from_machine(self, MachineErrorType::MethodReturnedUndefined(name.to_string()),));
                }

                self.set_result_val(v);

                if pop_params {

                    self.stack_pop_amount(params_num)?;
                }

                // self.gc_scope.remove_norefs(); //hmm called already with set_result? and possibly on stack_pop_amount(params_num>0)

                Ok(())
            }
            Err(e) => {
                if e.build.is_none() {
                    Err(MachineError::from_machine(&self, e.error_type))
                } else {
                    Err(e)
                }
            }
        }
    }

    //google says so
    fn inner_call_vm_method_entry(
        &mut self,
        params_num: usize,
        entry: &MethodEntry<C>,
        pop_params: bool,
        symbol_ind: usize, //call_name
        call_name:StringVal,
        is_tail: bool,
    ) -> Result<bool, MachineError> {
        match &entry.method_type {
            MethodType::BuildFunc { build, } => {

                self.inner_call_build_func(params_num, 0, build.clone(), 0, false,pop_params, Some(call_name.clone()),is_tail)?;
                Ok(true)
            }
            MethodType::NonMut(_) | MethodType::Mut(_) => {
                self.inner_call_bound_func(params_num, entry, pop_params, call_name.as_str())?;
                Ok(false)
            }
        }
    }

    fn inner_call_build_func(&mut self, params_num:usize, captures_num :usize, build:BuildT, func_ind:usize,finish:bool,
        pop_params: bool, //google says so
        call_name: Option<StringVal>, //google says so
        is_tail: bool, //google says so
    ) -> Result<(),MachineError> {

        let stack_params_num=params_num+captures_num;
        let stack_params_start=self.stack.len()-stack_params_num; //todo error check?
        // self.debugger.push_frame_build_func(build.clone(), func_ind, stack_params_num, &self.stack, &self.result_val());

        let func = build.functions.get(func_ind).unwrap();

        let func_name=func.name_ind.map(|name_ind|build.symbols[name_ind as usize].clone());

        let def_name = func_name;
        // let param_types = self.get_stack_param_types(stack_params_num);

        //copy params
        for stack_ind in stack_params_start..stack_params_start+stack_params_num {

            let v=self.copy_val(self.get_stack_val(stack_ind)?)?;
            // *self.stack_mut().get_mut(stack_ind).unwrap()=v;

            self.set_stack_val(stack_ind, v)?;
        }

        //google says so (commented)
        // //fill missing params with nil
        // if stack_params_num < func.params_num {
        //     let dif = func.params_num - stack_params_num;
        //     self.stack.splice(stack_params_start .. stack_params_start,std::iter::repeat(Value::Nil).take(dif));
        //     // self.debugger.stack_insert_none(stack_params_start, dif);
        // }

        //google says so
        // fill missing params with nil
        let dif = (func.params_num as usize).saturating_sub(stack_params_num);
        if dif > 0 {
            self.stack.splice(
                stack_params_start..stack_params_start,
                std::iter::repeat(Value::Nil).take(dif),
            );
        }

        //google says so
        let pop_params_num = if pop_params {
            stack_params_num + dif
        } else {
            captures_num + dif
        };

        //
        // self.stack_frames.push(StackFrame {
        //     ret_build:self.cur_build.clone(),
        //     ret_instr_ind: self.instr_pos+ (if finish {0}else{1}),
        //     ret_instr_end:self.instr_end_pos,
        //     stack_params_num:if stack_params_num<func.params_num{func.params_num}else{stack_params_num},
        //     finish,
        //     stack_params_start,
        //     func_params_num :func.params_num,
        //     // info: FrameInfo::BoundFunc { name, param_types },
        //     info: FrameInfo::BuildFunc {
        //         def_name,
        //         call_name,
        //         build: build.clone(),
        //         func_ind,
        //         // param_types,
        //         captures_num,
        //     },
        //     // pop_params, //google says so
        //     pop_params_num, //google says so
        // });

        //google says so
        let new_stack_params_num = if stack_params_num < func.params_num as usize {
            func.params_num as usize
        } else {
            stack_params_num
        };

        let can_tail_reuse = is_tail
            && matches!(
                self.stack_frames.last().map(|f| &f.info),
                Some(FrameInfo::BuildFunc { .. })
            );

        if can_tail_reuse {
            let old_start = self.stack_frames.last().unwrap().stack_params_start;
            self.stack.drain(old_start..stack_params_start);
            self.gc_scope.remove_norefs();

            let frame = self.stack_frames.last_mut().unwrap();
            frame.stack_params_num = new_stack_params_num;
            frame.func_params_num = func.params_num as usize;
            frame.pop_params_num = pop_params_num;
            frame.info = FrameInfo::BuildFunc {
                def_name,
                call_name,
                build: build.clone(),
                func_ind,
                captures_num,
            };
        } else {
            self.stack_frames.push(StackFrame {
                ret_build: self.cur_build.clone(),
                ret_instr_ind: self.instr_pos + (if finish { 0 } else { 1 }),
                ret_instr_end: self.instr_end_pos,
                stack_params_num: new_stack_params_num,
                finish,
                stack_params_start,
                func_params_num: func.params_num as usize,
                info: FrameInfo::BuildFunc {
                    def_name,
                    call_name,
                    build: build.clone(),
                    func_ind,
                    captures_num,
                },
                pop_params_num,
            });
        }


        //
        self.cur_build=Some(build.clone());
        self.instr_pos=func.instruct_start_pos as usize;
        self.instr_end_pos= (func.instruct_start_pos+func.instruct_len) as usize;//self.get_instr_end_ind();

        Ok(())
    }

    fn inner_call_value(&mut self, params_num:usize, v:Value, finish:bool,
        call_name: Option<StringVal>, //google says so
        is_tail: bool, //google says so
    ) -> Result<bool,MachineError> {
        // println!("~== {params_num} : {}",self.stack.len());
        if v.is_custom::<Closure>() {

            let data=v.as_custom().data_clone::<Closure>()?;

            let func_build=data.build.clone();
            let func_ind=data.func_ind;

            let captures_num = data.captures.len();
            // let params_num = params_num+captures_num;

            for x in data.captures.iter() {
                self.push_stack_val(x.clone_root())?;
                // self.debugger.set_stack_from_last();
            }

            // self.inner_call_build_func(params_num, captures_num, func_build, func_ind, finish,true,call_name)?;
            self.inner_call_build_func(params_num, captures_num, func_build, func_ind, finish,true,call_name, is_tail)?; //google says so

            Ok(true)
        } else {
            // self.stack_push_params([v.clone_root()])?;
            self.push_stack_val(v.clone_root())?;
            // self.debugger.set_stack_from_last();

            // println!("~=== {params_num} : {}",self.stack.len());
            // if let Some(x)=self.get_method("call", params_num+1)
            if let Some(entry) = self.get_method_entry_by_id(CALL_METHOD_ID, params_num + 1) //google says so
            {
                // // self.debugger.add_func_name("call");
                // let call_sym = call_name.unwrap_or_else(|| StringVal::new("call")); //google says so
                let call_sym = call_name.unwrap_or_else(|| { //google says so
                    self.lib_scope
                        .get_method_name(CALL_METHOD_ID)
                        .cloned()
                        .unwrap_or_else(|| StringVal::new("call"))
                });
                // self.inner_call_vm_method(params_num+1, x,true,call_sym)
                let symbol_ind=999;
                //call_sym used ref?
                self.inner_call_vm_method_entry(params_num + 1, &entry, true, symbol_ind,call_sym.clone(),is_tail) //google says so

                //
                // self.instr_pos+=1; //gooogle says so (commented)

                // self.debugger.move_instr_pos(self.instr_pos);

                //
                // Ok(true)
            } else {
            // }

            // if let Some(_)=self.inner_try_call_method("call",params_num+1)? {
            //     Ok(true)
            // } else {
                self.stack_pop_amount(1)?;
                // println!("noo {params_num}");
                Err(MachineError::from_machine(self,  MachineErrorType::ValueNotAFunc(v.type_string()) ))
            }
        }
    }


    //google says so (all below)

    #[inline]
    fn inline_cache_slot_ind(build_ptr: usize, instr_pos: usize) -> usize {
        ((build_ptr >> 4) ^ instr_pos) & INLINE_CACHE_MASK
    }

    fn resolve_build_method_id(&mut self, symbol_ind: usize) -> Option<usize> {
        let build = self.cur_build.as_ref().unwrap();
        let build_ptr = build.as_ptr_usize();
        let lib_scope = self.lib_scope;
        let ids = self.build_method_ids.entry(build_ptr).or_insert_with(|| {
            build
                .symbols
                .iter()
                .map(|sym| lib_scope.get_method_id(sym.as_str()))
                .collect()
        });
        ids.get(symbol_ind).copied().flatten()
    }

    fn get_cached_method_entry(
        &mut self,
        instr_pos: usize,
        symbol_ind: usize,
        params_num: usize,
    ) -> Option<Arc<MethodEntry<C>>> {
        let params_start = self.stack.len() - params_num;
        let build_ptr = self.cur_build.as_ref().unwrap().as_ptr_usize();

        if params_num <= INLINE_CACHE_MAX_PARAMS {
            let stamps = LibScope::<C>::stamp_params::<INLINE_CACHE_MAX_PARAMS>(
                ParamSlice::Reversed(&self.stack[params_start..]),
            )?;
            let slot_ind = Self::inline_cache_slot_ind(build_ptr, instr_pos);
            let slot = &self.inline_cache[slot_ind];

            if slot.build_ptr == build_ptr
                && slot.instr_pos == instr_pos
                && slot.params_len == params_num as u8
                && slot.stamps[..params_num] == stamps[..params_num]
            {
                if let Some(entry) = &slot.entry {
                    return Some(Arc::clone(entry));
                }
            }

            let method_id = self.resolve_build_method_id(symbol_ind)?;
            let entry = self.lib_scope.get_method_entry_by_id(
                method_id,
                ParamSlice::Reversed(&self.stack[params_start..]),
            )?;

            self.inline_cache[slot_ind] = InlineCacheSlot {
                build_ptr,
                instr_pos,
                params_len: params_num as u8,
                stamps,
                entry: Some(Arc::clone(&entry)),
            };

            Some(entry)
        } else {
            let method_id = self.resolve_build_method_id(symbol_ind)?;
            self.lib_scope.get_method_entry_by_id(
                method_id,
                ParamSlice::Reversed(&self.stack[params_start..]),
            )
        }
    }

    fn get_method_entry_by_name(
        &self,
        method_name: &str,
        params_num: usize,
    ) -> Option<Arc<MethodEntry<C>>> {
        let method_id = self.lib_scope.get_method_id(method_name)?;
        self.get_method_entry_by_id(method_id, params_num)
    }

    fn get_method_entry_by_id(
        &self,
        method_id: usize,
        params_num: usize,
    ) -> Option<Arc<MethodEntry<C>>> {
        let params_start = self.stack.len() - params_num;
        self.lib_scope
            .get_method_entry_by_id(method_id, ParamSlice::Reversed(&self.stack[params_start..]))
    }

    //


    fn format_func_name(def_name: Option<&StringVal>, call_name: Option<&StringVal>) -> String {
        match (def_name, call_name) {
            (Some(def), Some(call)) if def.as_str() != call.as_str() => {
                format!("{} [{}]", call.as_str(), def.as_str()) // e.g. "def [abc]"
            }
            (Some(def), _) => def.as_str().to_string(),             // e.g. "abc"
            (None, Some(call)) => format!("{} [<anonymous>]", call.as_str()), // e.g. "def [<anonymous>]"
            (None, None) => "<anonymous>".to_string(),
        }
    }
    pub fn print_stack(&self) {
        //google says so
        eprintln!("Stack:");
        for (i, x) in self.stack.iter().enumerate().rev() {
            let j = self.stack.len() - i - 1;
            eprintln!("\t{j}: {x:?}");
        }
    }

    pub fn print_stack_trace(&self, show_src:bool,) {
        //google says so
        eprintln!("Stack Trace:");

        let mut active_build = self.cur_build.as_ref();
        let mut active_instr_pos = self.instr_pos;

        for (i, frame) in self.stack_frames.iter().rev().enumerate() {
            let frame_build = active_build;
            let frame_instr_pos = active_instr_pos;

            active_build = frame.ret_build.as_ref();
            active_instr_pos = frame.ret_instr_ind.saturating_sub(1);

            // if skip_first && i == 0 {
            //     continue;
            // }

            match &frame.info {
                FrameInfo::BuildFunc {
                    def_name,
                    call_name,
                    build,
                    func_ind,
                    captures_num,
                } => {
                    let func_display = Self::format_func_name(def_name.as_ref(), call_name.as_ref());

                    let end = frame.stack_params_start + frame.stack_params_num;
                    let split = end.saturating_sub(*captures_num);

                    // User parameters sit in reverse push order at [stack_params_start .. split]
                    let params = self.stack[frame.stack_params_start..split]
                        .iter()
                        .rev()
                        .map(|v| v.type_string())
                        .collect::<Vec<_>>()
                        .join(", ");

                    // Captured variables sit in reverse push order at [split .. end]
                    let captures = if *captures_num == 0 {
                        String::new()
                    } else {
                        let cap_str = self.stack[split..end]
                            .iter()
                            .rev()
                            .map(|v| v.type_string())
                            .collect::<Vec<_>>()
                            .join(", ");
                        format!("[{cap_str}]")
                    };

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

                    let loc = build.instr_locs.get(&(frame_instr_pos as InstrPos)).copied();

                    eprint!(
                        "\tBuildFunc({path:?},{func_ind},{instr_rel_ind}/{instr_rel_len}) :: {func_display}({params}){captures}"
                    );

                    if let Some(loc) = loc {
                        eprint!(", at {loc}");
                    }
                    eprintln!();

                    if show_src {
                        if let (Some(src), Some(loc)) = (build.src.as_ref().map(|s| s.as_str()), loc) {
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
                    let loc = build.instr_locs.get( &(frame_instr_pos as InstrPos)).copied();

                    eprint!(
                        "\tInclude({path:?},{}/{})",
                        frame_instr_pos, build.main_instruct_len
                    );

                    if let Some(loc) = loc {
                        eprint!(", at {loc}");
                    }
                    eprintln!();

                    if show_src {
                        if let (Some(src), Some(loc)) = (build.src.as_ref().map(|s| s.as_str()), loc) {
                            eprintln!("{}", error_line_src(src, loc));
                        }
                    }
                }
                FrameInfo::Main { build } => {
                    let b = frame_build.unwrap_or(build);
                    let path = b.path.as_ref().map(|x| x.to_string_lossy().into_owned());
                    let loc = b.instr_locs.get( &(frame_instr_pos as InstrPos)).copied();

                    eprint!("\tMain({path:?},{}/{})", frame_instr_pos, b.main_instruct_len);

                    if let Some(loc) = loc {
                        eprint!(", at {loc}");
                    }
                    eprintln!();

                    if show_src {
                        if let (Some(src), Some(loc)) = (build.src.as_ref().map(|s| s.as_str()), loc) {
                            eprintln!("{}", error_line_src(src, loc));
                        }
                    }
                }
            }
        }
    }

}


