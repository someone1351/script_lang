pub mod error;
mod include_manager;
mod loc_manager;
pub mod misc;
mod node;
mod node_type;
mod symbol_manager;


use super::super::build::*;
use error::*;
use include_manager::*;
use loc_manager::*;
pub use misc::*;
use node::*;
use node_type::*;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::Path,
};
use symbol_manager::*;

fn to_u16(v: usize, loc: Loc, what: &'static str) -> Result<u16, LirCompileError> {
    u16::try_from(v).map_err(|_| LirCompileError {loc,error_type: LirCompileErrorType::LimitExceeded(what),})
}

fn to_u32(v: usize, loc: Loc, what: &'static str) -> Result<u32, LirCompileError> {
    u32::try_from(v).map_err(|_| LirCompileError {loc,error_type: LirCompileErrorType::LimitExceeded(what),})
}

#[derive(Debug, Clone)]
pub struct Lir<'a> {
    pub nodes: Vec<LirNode<'a>>,
    pub funcs: Vec<LirFunc<'a>>,
    pub body_node_ind: usize,
    pub last_node_ind: usize,
}

impl<'a> Lir<'a> {
    pub fn new() -> Self {
        Self {
            nodes: vec![LirNode::new(LirNodeType::Root, None, 0, 0)],
            funcs: Default::default(),
            body_node_ind: 0,
            last_node_ind: 0,
        }
    }

    fn body_node_mut(&mut self) -> &mut LirNode<'a> {
        self.nodes.get_mut(self.body_node_ind).unwrap()
    }
    fn body_node(&self) -> &LirNode<'a> {
        self.nodes.get(self.body_node_ind).unwrap()
    }

    // fn last_node_mut(&mut self) -> &mut LirNode<'a> {
    //     self.nodes.get_mut(self.last_node_ind).unwrap()
    // }

    fn get_node(&self, node_ind: usize) -> &LirNode<'a> {
        self.nodes.get(node_ind).unwrap()
    }
    fn get_node_mut(&mut self, node_ind: usize) -> &mut LirNode<'a> {
        self.nodes.get_mut(node_ind).unwrap()
    }

    fn add_next(&mut self, node_type: LirNodeType<'a>) {
        // let mut stack_pushed_num = 0;

        // //on not func
        // if let LirNodeType::Function { .. } = &node_type {
        // } else {
        //     for child_ind in (0..self.body_node().children.len()).rev() {
        //         let &child_node_ind = self.body_node().children.get(child_ind).unwrap();

        //         //on child not func
        //         if let LirNodeType::Function { .. } = self.get_node(child_node_ind).node_type {
        //         } else {
        //             stack_pushed_num = self.get_node(child_node_ind).stack_pushed_num;
        //             break;
        //         }
        //     }
        // }

        //
        let child_ind = self.body_node().children.len();

        let node = LirNode::new(
            node_type,
            Some(self.body_node_ind),
            child_ind,
            self.body_node().depth + 1,
        );
        // node.stack_pushed_num = stack_pushed_num;

        let node_ind = self.nodes.len();
        self.nodes.push(node);

        self.body_node_mut().children.push(node_ind);
        self.last_node_ind = node_ind;
    }

    fn add_body(&mut self, node_type: LirNodeType<'a>) {
        self.add_next(node_type);
        // self.last_node_mut().stack_pushed_num=0; //what was this for?
        self.body_node_ind = self.last_node_ind;
    }

    fn end_body(&mut self)  {
        // if let Some(&child_node_ind) = self.body_node().children.last() {
        //     let stack_pushed_num = self.get_node(child_node_ind).stack_pushed_num;

        //     if stack_pushed_num != 0 {
        //         return Err(LirError::PushValuesNotZero(stack_pushed_num));
        //     }
        // }

        //
        let parent_ind = self.body_node_mut().parent.unwrap();
        self.last_node_ind = self.body_node_ind;
        self.body_node_ind = parent_ind;

        //

    }

    // //google
    // fn body_stack_pushed_num(&self, body_ind: usize) -> usize {
    //     let body = self.get_node(body_ind);

    //     for &child_ind in body.children.iter().rev() {
    //         let child = self.get_node(child_ind);

    //         if !matches!(child.node_type, LirNodeType::Function { .. }) {
    //             return child.stack_pushed_num;
    //         }
    //     }

    //     0
    // }

    //
    pub fn block_start(&mut self, block_label: Option<&'a str>, loc: Loc) {
        self.add_body(LirNodeType::Block {
            label: block_label,
            loc,
        });
    }

    pub fn block_end(&mut self) -> Result<(), LirError> {
        let LirNodeType::Block { .. } = self.body_node().node_type else {
            return Err(LirError::ClosingBlockNotMatching);
        };
        self.end_body();
        Ok(())
    }

    // pub fn pop_all_params(&mut self, loc: Loc) {
    //     let amount = self.body_stack_pushed_num(self.body_node_ind);

    //     if amount > 0 {
    //         self.add_next(LirNodeType::StackPop { amount, loc });

    //         self.last_node_mut().stack_pushed_num = 0;
    //     }
    // }

    pub fn pop_params(&mut self, params_num: usize, loc: Loc) {
        // if self.body_stack_pushed_num(self.body_node_ind) < params_num {
        //     return Err(LirError::NotEnoughParamsOnStack);
        // }

        if params_num != 0 {
            self.add_next(LirNodeType::StackPop {
                amount: params_num,
                loc,
            });
            // self.last_node_mut().stack_pushed_num -= params_num;
        }
    }

    pub fn func_start(
        &mut self,
        // in_params: Vec<(&'a str, bool)>, //name,is_ref
        in_params: Vec<&'a str>,
        // captures: Vec<LirCapture<'a>>,   //new
        has_env: bool,
        variadic: bool,
        name: Option<&'a str>,
        loc: Loc,
    ) -> Result<usize, LirError> {
        if variadic && in_params.is_empty() {
            return Err(LirError::FuncParamsZeroAndVariadic);
        }

        //
        let mut seen_params = HashSet::with_capacity(in_params.len());

        for (i, &param) in in_params.iter().enumerate() {
            if !seen_params.insert(param) {
                return Err(LirError::DuplicateFuncParam(i, param.to_string()));
            }
        }

        //
        let node_ind = self.nodes.len();
        let func_ind = self.funcs.len();

        //
        self.add_body(LirNodeType::Function { func_ind, loc });

        //
        let func_params = in_params
            .iter()
            .enumerate()
            .filter_map(|(i, &param_name)| {
                (!variadic || i != in_params.len() - 1).then_some(LirFuncParam {
                    name: param_name,
                    stack_ind: 0,
                    // is_ref,
                })
            })
            .collect::<Vec<_>>();

        self.funcs.push(LirFunc {
            params: func_params,
            // captures,
            variadic,
            node_ind,
            name,
            has_env,
            // env_stack_ind: 0,
        });

        //
        self.result_void();

        //
        Ok(func_ind)
    }

    pub fn func_end(&mut self) -> Result<(), LirError> {
        let &LirNodeType::Function { .. } = &self.body_node().node_type else {
            return Err(LirError::ClosingFunctionNotMatching);
        };
        self.end_body();
        Ok(())
    }

    fn find_enclosing_block(
        &self,
        block_offset: usize,
        block_label: Option<&'a str>,
    ) -> Result<usize, LirError> {
        let mut cur_node_ind = self.body_node_ind;
        let mut i = 0;

        while let LirNodeType::Block { label, .. } = self.nodes[cur_node_ind].node_type {
            let matches = match block_label {
                None => true,
                Some(target) => label == Some(target),
            };

            if matches {
                if i == block_offset {
                    return Ok(cur_node_ind);
                }
                i += 1;
            }

            cur_node_ind = self.nodes[cur_node_ind].parent.unwrap();
        }

        match block_label {
            None => Err(LirError::BlockOffsetNotFound(block_offset)),
            Some(target) => Err(LirError::BlockLabelNotFound(
                target.to_string(),
                block_offset,
            )),
        }
    }

    pub fn to_block_start(
        &mut self,
        cond: JmpCond,
        block_offset: usize, // acts as `skip` when `block_label.is_some()`
        block_label: Option<&'a str>,
        pop_params: usize,
        loc: Loc,
    ) -> Result<(), LirError> {
        let block_node_ind = self.find_enclosing_block(block_offset, block_label)?;
        self.add_next(LirNodeType::ToBlockStart {
            cond,
            block_node_ind,
            pop_params,
            loc,
        });
        Ok(())
    }

    pub fn to_block_end(
        &mut self,
        cond: JmpCond,
        block_offset: usize, // acts as `skip` when `block_label.is_some()`
        block_label: Option<&'a str>,
        pop_params: usize,
        loc: Loc,
    ) -> Result<(), LirError> {
        let block_node_ind = self.find_enclosing_block(block_offset, block_label)?;
        self.add_next(LirNodeType::ToBlockEnd {
            cond,
            block_node_ind,
            pop_params,
            loc,
        });
        Ok(())
    }

    pub fn stack_swap(&mut self, loc: Loc) {
        // if self.body_stack_pushed_num(self.body_node_ind) < 2 {
        //     return Err(LirError::NotEnoughParamsOnStack);
        // }

        self.add_next(LirNodeType::StackSwap { loc });
    }

    pub fn stack_rot_right(&mut self, loc: Loc) {
        // if self.body_stack_pushed_num(self.body_node_ind) < 3 {
        //     return Err(LirError::NotEnoughParamsOnStack);
        // }

        self.add_next(LirNodeType::StackRotRight { loc });
    }

    pub fn stack_rot_left(&mut self, loc: Loc) {
        // if self.body_stack_pushed_num(self.body_node_ind) < 3 {
        //     return Err(LirError::NotEnoughParamsOnStack);
        // }

        self.add_next(LirNodeType::StackRotLeft { loc });
    }

    pub fn stack_dup(&mut self, loc: Loc) {
        // if self.body_stack_pushed_num(self.body_node_ind) == 0 {
        //     return Err(LirError::NotEnoughParamsOnStack);
        // }

        self.add_next(LirNodeType::StackDup { loc });
        // self.last_node_mut().stack_pushed_num += 1;
    }

    pub fn stack_pop(&mut self, amount: usize, loc: Loc) {
        // let pushed = self.body_stack_pushed_num(self.body_node_ind);

        // if pushed == 0 {
        //     return Err(LirError::StackSizeAlreadyZero); //needed? why not use NotEnoughParamsOnStack?
        // }

        // if pushed < amount {
        //     return Err(LirError::NotEnoughParamsOnStack);
        // }

        self.add_next(LirNodeType::StackPop { amount, loc });
        // self.last_node_mut().stack_pushed_num -= amount;

    }

    pub fn stack_param_push(&mut self, loc: Loc) {
        self.add_next(LirNodeType::StackPush { loc });
        // self.last_node_mut().stack_pushed_num += 1;
    }

    pub fn result_string(&mut self, val: &'a str, loc: Loc) {
        self.add_next(LirNodeType::ResultString { val, loc });
    }
    pub fn result_bool(&mut self, v: bool) {
        self.add_next(LirNodeType::ResultBool(v));
    }
    pub fn result_int(&mut self, v: i64) {
        self.add_next(LirNodeType::ResultInt(v));
    }
    pub fn result_float(&mut self, v: f64) {
        self.add_next(LirNodeType::ResultFloat(v));
    }
    pub fn result_void(&mut self) {
        self.add_next(LirNodeType::ResultVoid);
    }
    pub fn result_nil(&mut self) {
        self.add_next(LirNodeType::ResultNil);
    }
    pub fn result_vararg(&mut self) {
        self.add_next(LirNodeType::ResultVararg);
    }

    /// Allocates a temporary local slot on the current block/function without emitting a DeclVar marker.
    pub fn alloc_temp(&mut self) -> LirAccessVar<'a> {
        let node_ind = self.body_node_ind;
        let node = self.get_node_mut(node_ind);
        let local_ind = node.local_refs.len();

        node.local_refs.push(false);
        node.local_stack_inds.push(0);

        LirAccessVar::Local {
            node_ind,
            local_ind,
        }
    }

    /// Allocates a user-declared local slot and emits LirNodeType::DeclVar for backward-goto reset tracking.
    pub fn decl_local(&mut self, is_ref: bool, loc: Loc) -> LirAccessVar<'a> {
        let node_ind = self.body_node_ind;
        let node = self.get_node_mut(node_ind);
        let local_ind = node.local_refs.len();

        node.local_refs.push(is_ref);
        node.local_stack_inds.push(0);

        self.add_next(LirNodeType::DeclVar { local_ind, loc });

        LirAccessVar::Local { node_ind, local_ind, }
    }

    //
    pub fn get_var(&mut self, var: LirAccessVar<'a>, allow_undefined: bool, loc: Loc) {
        self.add_next(LirNodeType::GetVar {
            var,
            allow_undefined,
            loc,
        });
    }
    pub fn set_var(&mut self, var: LirAccessVar<'a>, allow_void: bool, loc: Loc) {
        if let LirAccessVar::Const { .. } = var {
            unreachable!();
        };
        if !allow_void {
            self.copy_result(loc);
        }
        self.add_next(LirNodeType::SetVar {
            var,
            allow_void,
            loc,
        });
    }

    pub fn call_method(
        &mut self,
        name: &'a str,
        params_num: usize,
        const_fallback: bool,
        loc: Loc,
    )  {
        //google
        // // self.block_start(None, loc);
        self.resolve_method(name, params_num, loc);

        if const_fallback {
            self.block_start(None, loc);
            self.to_block_end(JmpCond::HasMethod, 0, None,0,loc).unwrap();
            self.get_var(LirAccessVar::Const { name }, true, loc);
            self.block_end().unwrap();
        }

        for offset in 0..params_num {
            self.copy_stack_offset(offset, true, loc);
        }

        self.add_next(LirNodeType::CallResult {
            params_num,
            call_name: Some(name),
            is_tail: false,
            use_method: true,
            use_result: const_fallback,
            throw_error: true,
            pop_params:true,
            loc,
        });
        // self.last_node_mut().stack_pushed_num -= params_num;

        // // self.block_end()?;

    }
    // pub fn try_call_method(
    //     &mut self,
    //     name: &'a str,
    //     params_num: usize,
    //     loc: Loc,
    // ) -> Result<(), LirError> {
    //     if self.body_stack_pushed_num(self.body_node_ind) < params_num {
    //         return Err(LirError::NotEnoughParamsOnStack);
    //     }

    //     self.add_next(LirNodeType::TryCallMethod {
    //         name,
    //         params_num,
    //         is_tail: false,
    //         loc,
    //     });

    //     Ok(())
    // }
    pub fn call_result(
        &mut self,
        params_num: usize,
        call_name: Option<&'a str>,
        pop_params: bool,
        loc: Loc,
    )   {
        // if self.body_stack_pushed_num(self.body_node_ind) < params_num {
        //     return Err(LirError::NotEnoughParamsOnStack);
        // }

        // // self.add_next(LirNodeType::CallResult {
        // //     params_num,
        // //     call_name,
        // //     is_tail: false,
        // //     loc,
        // // });

        // // self.last_node_mut().stack_pushed_num -= params_num;

        //google
        // // self.block_start(None, loc);
        for offset in 0..params_num {
            self.copy_stack_offset(offset, false, loc);
        }
        self.add_next(LirNodeType::CallResult {
            params_num,
            call_name,
            is_tail: false,
            use_method: false,
            use_result: true,
            throw_error: true,
            loc,
            pop_params,
        });

        // if pop_params {
        //     self.last_node_mut().stack_pushed_num -= params_num;

        // }
        // // self.block_end()?;

        //
    }

    pub fn include(&mut self, name: &'a str, loc: Loc) {
        self.add_next(LirNodeType::Include { name, loc });
    }

    pub fn label(&mut self, id: usize, loc: Loc) {
        self.add_next(LirNodeType::Label { id, loc });
    }
    pub fn goto(&mut self, cond: JmpCond, id: usize, pop_params: usize,loc: Loc) {
        self.add_next(LirNodeType::Goto {
            cond,
            label_node_ind: None,
            loc,
            id,
            pop_params,
        });
    }


    fn calc_var_stack_offset(
        &self,
        var: LirAccessVar<'a>,
        stack_size: usize,
    ) -> Option<usize> //Option<(usize, bool)>
    {
        match var {
            LirAccessVar::Const { .. } | LirAccessVar::Env { .. } => None,
            LirAccessVar::Local {
                node_ind,
                local_ind,
            } => {
                let node = self.get_node(node_ind);
                let local_stack_ind = node.local_stack_inds[local_ind];
                let stack_offset = stack_size - local_stack_ind - 1;
                // let is_ref = node.local_refs[local_ind];
                // Some((stack_offset, is_ref))
                Some(stack_offset)
            }
            LirAccessVar::Param {
                func_ind,
                param_ind,
            } => {
                let param = &self.funcs[func_ind].params[param_ind];
                let stack_offset = stack_size - param.stack_ind - 1;
                // Some((stack_offset, param.is_ref))
                Some(stack_offset)
            }
            // LirAccessVar::Capture {
            //     func_ind,
            //     capture_ind,
            // } => {
            //     let capture = &self.funcs[func_ind].captures[capture_ind];
            //     let stack_offset = stack_size - capture.stack_ind - 1;
            //     Some((stack_offset, capture.is_ref))
            // }
        }
    }

    fn calc_labels_gotos(
        &mut self,
        goto_decls: &mut HashMap<usize, Vec<LirAccessVar<'a>>>,
    ) -> Result<(), LirCompileError> {
        // Per-scope maps of `label_id -> label_node_ind` (starts with Root's scope).
        let mut labels_stack: Vec<HashMap<usize, usize>> = vec![HashMap::new()];
        // Per-scope lists of unresolved `goto_node_ind`s collected inside that scope.
        let mut gotos_stack: Vec<Vec<usize>> = vec![Vec::new()];

        // Iterative depth-first traversal state starting at Root (node 0).
        let mut cur_node_ind = 0;
        let mut child_ind_stack = vec![0];

        while let Some(&child_ind) = child_ind_stack.last() {
            let cur_node = self.get_node(cur_node_ind);
            let cur_node_type = self.get_node(cur_node_ind).node_type;


            // Pre-order hook (runs once when first entering `cur_node_ind`).
            if child_ind == 0 {
                match cur_node_type {
                    // Push a fresh label/goto scope when entering a Function or Block.
                    // (Root already has its initial entry pushed before the loop.)
                    LirNodeType::Function { .. } | LirNodeType::Block { .. } => {
                        labels_stack.push(HashMap::new());
                        gotos_stack.push(Vec::new());
                    }
                    // Register a Label in the current innermost scope and reject duplicates.
                    LirNodeType::Label { id, loc } => {
                        let cur_labels = labels_stack.last_mut().unwrap();
                        if cur_labels.contains_key(&id) {
                            return Err(LirCompileError {
                                loc,
                                error_type: LirCompileErrorType::LabelDupl(id.to_string()),
                            });
                        }
                        cur_labels.insert(id, cur_node_ind);
                    }
                    // Record a Goto in the current scope so it can be resolved when this scope exits.
                    LirNodeType::Goto { .. } => {
                        gotos_stack.last_mut().unwrap().push(cur_node_ind);
                    }
                    _ => {}
                }
            }

            // Advance to the next child if any remain; otherwise run the post-order hook.
            if child_ind < cur_node.children.len() {
                *child_ind_stack.last_mut().unwrap() += 1;
                child_ind_stack.push(0);
                cur_node_ind = cur_node.children[child_ind];
            } else {
                // Post-order hook (all children of `cur_node_ind` have been visited).
                match cur_node_type {
                    LirNodeType::Root | LirNodeType::Function { .. } | LirNodeType::Block { .. } => {
                        // Pop all unresolved gotos accumulated in this scope (including any
                        // bubbled up from inner `Block`s).
                        let cur_gotos = gotos_stack.pop().unwrap();

                        for goto_node_ind in cur_gotos {
                            let LirNodeType::Goto { id, loc, .. } =
                                self.get_node(goto_node_ind).node_type
                            else {
                                panic!();
                            };

                            // Check if the target label was declared directly in this scope.
                            if let Some(&label_node_ind) = labels_stack.last().unwrap().get(&id) {
                                // 1. Link the Goto node to its resolved target Label node.
                                if let LirNodeType::Goto {
                                    label_node_ind: target,
                                    ..
                                } = &mut self.get_node_mut(goto_node_ind).node_type
                                {
                                    *target = Some(label_node_ind);
                                }

                                // 2. Walk up from `goto_node_ind` to find its ancestor sibling
                                //    that sits directly under `cur_node_ind` (the label's parent).
                                let label_node = self.get_node(label_node_ind);
                                let mut goto_sibling_ind = goto_node_ind;
                                while self.get_node(goto_sibling_ind).parent != Some(cur_node_ind) {
                                    goto_sibling_ind =
                                        self.get_node(goto_sibling_ind).parent.unwrap();
                                }

                                // 3. Determine the range of sibling nodes strictly between the
                                //    goto's ancestor sibling and the label node (handles both
                                //    forward jumps and backward jumps).
                                let goto_child_ind = self.get_node(goto_sibling_ind).child_ind;
                                let label_child_ind = label_node.child_ind;
                                let (start_child, end_child) = if goto_child_ind < label_child_ind {
                                    (goto_child_ind + 1, label_child_ind)
                                } else {
                                    (label_child_ind + 1, goto_child_ind)
                                };

                                // 4. Collect every `DeclVar` sibling crossed by this jump so
                                //    codegen can reset/initialize those locals if needed.
                                let parent_children = &self.get_node(cur_node_ind).children;
                                let mut decls = Vec::new();
                                for &sib_ind in &parent_children[start_child..end_child] {
                                    if let LirNodeType::DeclVar { local_ind, .. } =
                                        self.get_node(sib_ind).node_type
                                    {
                                        decls.push(LirAccessVar::Local {
                                            node_ind: cur_node_ind,
                                            local_ind,
                                        });
                                    }
                                }
                                if !decls.is_empty() {
                                    goto_decls.insert(goto_node_ind, decls);
                                }
                            } else if matches!(cur_node_type, LirNodeType::Block { .. }) {
                                // Label not found in this Block: bubble the goto up to the
                                // enclosing scope so it can match an ancestor label.
                                gotos_stack.last_mut().unwrap().push(goto_node_ind);
                            } else {
                                // Reached a Function or Root boundary without finding the label:
                                // disallow jumping out of a function or past Root.
                                return Err(LirCompileError {
                                    loc,
                                    error_type: LirCompileErrorType::LabelNotFound(id.to_string()),
                                });
                            }
                        }

                        // Discard this scope's label table now that it has exited.
                        labels_stack.pop();
                    }
                    _ => {}
                }

                // Move back up to the parent node, or finish if we just exited Root.
                child_ind_stack.pop();
                if let Some(parent_ind) = self.get_node(cur_node_ind).parent {
                    cur_node_ind = parent_ind;
                } else {
                    break;
                }
            }
        }

        Ok(())
    }



    pub fn compile(
        mut self,
        version: usize,
        path: Option<&Path>,
        src: Option<StringVal>,
    ) -> Result<Build, LirCompileError> {

        // if let Some((last_child_node_ind, last_child)) = self
        //     .get_node(0)
        //     .children
        //     .last()
        //     .map(|&last_child_node_ind| (last_child_node_ind, self.get_node(last_child_node_ind)))
        // {
        //     if last_child.stack_pushed_num != 0 {
        //         return Err(LirCompileError {
        //             loc: self.node_loc(last_child_node_ind),
        //             error_type: LirCompileErrorType::PushValuesNotZero(last_child.stack_pushed_num),
        //         });
        //     }
        // }

        let mut label_to_ends = HashMap::<usize, Vec<usize>>::new();
        let mut goto_decls = HashMap::<usize, Vec<LirAccessVar<'a>>>::new();
        self.calc_labels_gotos( &mut goto_decls)?;
        // self.validate_gotos()?;
        // self.validate_block_tos()?;
        // self.calc_stack();
        // let jump_pops = self.analyze_stack()?;
        let (jump_pops, reachable) = self.analyze_stack()?; //google


        self.mark_tail_calls();

        let mut include_inds = IncludeManager::new(path);
        let mut symbol_inds = SymbolManager::new();
        let mut loc_inds = LocManager::new();

        let mut block_start_instr_inds = HashMap::<usize, usize>::new();
        let mut block_to_ends = HashMap::<usize, Vec<usize>>::new();
        let mut label_start_instr_inds = HashMap::<usize, usize>::new();

        let mut instrs_stk: Vec<Vec<Instruction>> = vec![Vec::new(); self.funcs.len() + 1];
        let mut instr_stk_inds: Vec<usize> = vec![0];

        let mut node_stk = vec![(0, false)];

        while let Some((cur_node_ind, exited)) = node_stk.pop() {
            let cur_node = self.nodes.get(cur_node_ind).unwrap();

            //google
            if !reachable[cur_node_ind] {
                match cur_node.node_type {
                    LirNodeType::Function { func_ind, .. } if exited => {
                        instr_stk_inds.pop().unwrap();
                    }
                    LirNodeType::Function { func_ind, .. } => {
                        instr_stk_inds.push(func_ind + 1);
                        node_stk.push((cur_node_ind, true));
                        node_stk.extend(cur_node.children.iter().rev().map(|&x| (x, false)));
                    }
                    _ if !exited => {
                        node_stk.extend(cur_node.children.iter().rev().map(|&x| (x, false)));
                    }
                    _ => {}
                }
                continue;
            }

            //
            let mut instructions = instrs_stk.get_mut(*instr_stk_inds.last().unwrap()).unwrap();

            match cur_node.node_type {
                LirNodeType::Root if exited => {

                    // let loc = if let Some(last_child_node_ind) = self.get_node(0).children.last().cloned()
                    // {
                    //     self.node_loc(last_child_node_ind)
                    // } else {
                    //     Loc::one()
                    // };

                    let loc = self.get_node(0).children.last().cloned()
                        .map(|id| self.node_loc(id))
                        .unwrap_or(Loc::zero());


                    let loc_ind = loc_inds.get(&loc)?;
                    if cur_node.env_slots_num > 0 {
                        instructions.push(Instruction::PopEnv { loc_ind });
                    }


                    if !cur_node.local_refs.is_empty() {
                        let amount = to_u16(cur_node.local_refs.len(), loc, "stack_amount")?;
                        instructions.push(Instruction::StackPop { amount, loc_ind });
                    }
                }
                LirNodeType::Root => {
                    // let loc = if let Some(first_child_node_ind) =
                    //     self.get_node(0).children.first().cloned()
                    // {
                    //     self.node_loc(first_child_node_ind)
                    // } else {
                    //     Loc::zero()
                    // };
                    let loc = self.get_node(0).children.first().cloned()
                        .map(|id| self.node_loc(id))
                        .unwrap_or(Loc::zero());
                    let loc_ind = loc_inds.get(&loc)?;
                    node_stk.push((cur_node_ind, true));
                    node_stk.extend(cur_node.children.iter().rev().map(|&x| (x, false)));

                    if !cur_node.local_refs.is_empty() {
                        let amount = to_u16(cur_node.local_refs.len(), loc, "stack_amount")?;
                        instructions.push(Instruction::StackLocals { amount, loc_ind });
                    }
                    // for (local_ind, &is_ref) in cur_node.local_refs.iter().enumerate() {
                    //     if is_ref {
                    //         let stack_offset =
                    //             cur_node.stack_size - cur_node.local_stack_inds[local_ind] - 1;
                    //         let stack_offset = to_u16(stack_offset, loc, "stack_offset")?;
                    //         instructions.push(Instruction::MakeStackVarRef {
                    //             stack_offset,
                    //             loc_ind,
                    //         });
                    //     }
                    // }

                    if cur_node.env_slots_num > 0 {
                        let slots_num = to_u16(cur_node.env_slots_num, loc, "env_slots_num")?;
                        instructions.push(Instruction::MakeEnv {
                            slots_num,
                            has_parent: false,
                            loc_ind,
                        });
                    }
                }
                LirNodeType::Block { loc, .. } if exited => {
                    let loc_ind = loc_inds.get(&loc)?;


                    if cur_node.env_slots_num > 0 {
                        instructions.push(Instruction::PopEnv { loc_ind });
                    }

                    if !cur_node.local_refs.is_empty() {
                        let amount = to_u16(cur_node.local_refs.len(), loc, "stack_amount")?;
                        instructions.push(Instruction::StackPop { amount, loc_ind });
                    }

                    if let Some(to_end_instr_inds) = block_to_ends.get(&cur_node_ind) {
                        let cur_instr_ind = to_u32(instructions.len(), loc, "instruction")?;
                        for &to_end_instr_ind in to_end_instr_inds.iter() {
                            let Instruction::Jmp { instr_pos, .. } =
                                instructions.get_mut(to_end_instr_ind).unwrap()
                            else {
                                panic!("scriptlang, lir, expected Jmp instr");
                            };
                            *instr_pos = cur_instr_ind;
                        }
                    }
                    block_to_ends.remove(&cur_node_ind);
                }
                LirNodeType::Block { loc, .. } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    node_stk.push((cur_node_ind, true));
                    node_stk.extend(cur_node.children.iter().rev().map(|&x| (x, false)));

                    if !cur_node.local_refs.is_empty() {
                        let amount = to_u16(cur_node.local_refs.len(), loc, "stack_amount")?;
                        instructions.push(Instruction::StackLocals { amount, loc_ind });
                    }
                    // for (local_ind, &is_ref) in cur_node.local_refs.iter().enumerate() {
                    //     if is_ref {
                    //         let stack_offset =
                    //             cur_node.stack_size - cur_node.local_stack_inds[local_ind] - 1;
                    //         let stack_offset = to_u16(stack_offset, loc, "stack_offset")?;
                    //         instructions.push(Instruction::MakeStackVarRef {
                    //             stack_offset,
                    //             loc_ind,
                    //         });
                    //     }
                    // }

                    if cur_node.env_slots_num > 0 {
                        let slots_num = to_u16(cur_node.env_slots_num, loc, "env_slots_num")?;
                        instructions.push(Instruction::MakeEnv {
                            slots_num,
                            has_parent: self.has_parent_env(cur_node_ind),
                            loc_ind,
                        });
                    }

                    block_start_instr_inds.insert(cur_node_ind, instructions.len());
                }
                LirNodeType::Function { func_ind, loc, .. } if exited => {
                    let loc_ind = loc_inds.get(&loc)?;
                    // let captures_num = self.funcs[func_ind].captures.len();

                    if cur_node.env_slots_num > 0 {
                        instructions.push(Instruction::PopEnv { loc_ind });
                    }

                    if !cur_node.local_refs.is_empty() {
                        let amount = to_u16(cur_node.local_refs.len(), loc, "stack_amount")?;
                        instructions.push(Instruction::StackPop { amount, loc_ind });
                    }

                    instr_stk_inds.pop().unwrap();
                    instructions = instrs_stk.get_mut(*instr_stk_inds.last().unwrap()).unwrap();

                    // for (capture_ind, capture) in self.funcs[func_ind].captures.iter().enumerate() {
                    //     let stack_size = capture_ind + cur_node.last_stack_size;

                    //     let (stack_offset, _) = self.calc_var_stack_offset(capture.var, stack_size).unwrap();
                    //     let stack_offset = to_u16(stack_offset, loc, "stack_offset")?;

                    //     instructions.push(Instruction::GetStackVar {
                    //         stack_offset,
                    //         allow_undefined: false,
                    //         loc_ind,
                    //     });

                    //     instructions.push(Instruction::StackPush { loc_ind });
                    // }

                    //
                    // let env_offset = if self.funcs[func_ind].has_env {
                    //     let env_stack_ind = self.find_parent_env_stack_ind(cur_node_ind)
                    //         .expect("function has_env=true but no enclosing active Env");
                    //     Some(to_u16(
                    //         cur_node.last_stack_size - env_stack_ind - 1,
                    //         loc,
                    //         "stack_offset",
                    //     )?)
                    // } else {
                    //     None
                    // };

                    // //
                    // let func_ind = to_u16(func_ind, loc, "func_ind")?;
                    // let captures_num = to_u16(captures_num, loc, "captures_num")?;
                    // instructions.push(Instruction::ResultFunc {
                    //     lambda_ind: func_ind,
                    //     captures_num,
                    // });

                    //
                    let lambda_ind = to_u16(func_ind, loc, "func_ind")?;
                    instructions.push(Instruction::ResultFunc {
                        lambda_ind,
                        // env_offset,
                        has_env: self.funcs[func_ind].has_env,
                    });
                    //
                    continue;
                }
                LirNodeType::Function { func_ind, loc, .. } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    // let func = &self.funcs[func_ind];

                    instr_stk_inds.push(func_ind + 1);
                    instructions = instrs_stk.get_mut(*instr_stk_inds.last().unwrap()).unwrap();

                    node_stk.push((cur_node_ind, true));
                    node_stk.extend(cur_node.children.iter().rev().map(|&x| (x, false)));

                    if !cur_node.local_refs.is_empty() {
                        let amount = to_u16(cur_node.local_refs.len(), loc, "stack_amount")?;
                        instructions.push(Instruction::StackLocals { amount, loc_ind });
                    }
                    // for param in func.params.iter() {
                    //     if param.is_ref {
                    //         let stack_offset = cur_node.stack_size - param.stack_ind - 1;
                    //         let stack_offset = to_u16(stack_offset, loc, "stack_offset")?;
                    //         instructions.push(Instruction::MakeStackVarRef {
                    //             stack_offset,
                    //             loc_ind,
                    //         });
                    //     }
                    // }
                    // // for (local_ind, &is_ref) in cur_node.local_refs.iter().enumerate() {
                    // //     if is_ref {
                    // //         let stack_offset =
                    // //             cur_node.stack_size - cur_node.local_stack_inds[local_ind] - 1;
                    // //         let stack_offset = to_u16(stack_offset, loc, "stack_offset")?;
                    // //         instructions.push(Instruction::MakeStackVarRef {
                    // //             stack_offset,
                    // //             loc_ind,
                    // //         });
                    // //     }
                    // // }


                    if cur_node.env_slots_num > 0 {
                        let slots_num = to_u16(cur_node.env_slots_num, loc, "env_slots_num")?;
                        instructions.push(Instruction::MakeEnv {
                            slots_num,
                            has_parent: self.has_parent_env(cur_node_ind),
                            loc_ind,
                        });
                    }

                }
                LirNodeType::ToBlockStart {
                    cond,
                    block_node_ind,
                    loc, ..
                } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    // let to_node = self.get_node(block_node_ind);
                    // let dif_stack_size = cur_node.stack_size - to_node.stack_size;
                    let dif_stack_size = jump_pops.get(&cur_node_ind).copied().unwrap_or(0); //google

                    let pop_envs = self.count_exited_envs(cur_node_ind, block_node_ind);
                    let cleanup_instrs = usize::from(dif_stack_size > 0) + pop_envs;

                    let jmp_cond = if
                        // dif_stack_size > 0
                        cleanup_instrs > 0
                    {
                        if cond != JmpCond::None {
                            let not_cond = cond.not();
                            // let instr_pos = to_u32(instructions.len() + 3, loc, "instruction")?;
                            let instr_pos = to_u32(instructions.len() + cleanup_instrs + 1, loc, "instruction")?;

                            instructions.push(Instruction::Jmp {
                                cond: not_cond,
                                instr_pos,
                                loc_ind,
                            });
                        }

                        for _ in 0..pop_envs {
                            instructions.push(Instruction::PopEnv { loc_ind });
                        }

                        if dif_stack_size > 0 {
                            let dif_stack_size = to_u16(dif_stack_size, loc, "stack_amount")?;

                            instructions.push(Instruction::StackPop {
                                amount: dif_stack_size,
                                loc_ind,
                            });
                        }

                        JmpCond::None
                    } else {
                        cond
                    };
                    let jmp_instr_ind = *block_start_instr_inds.get(&block_node_ind).unwrap();
                    let jmp_instr_ind = to_u32(jmp_instr_ind, loc, "instruction")?;
                    instructions.push(Instruction::Jmp {
                        // cond,
                        cond: jmp_cond,
                        instr_pos: jmp_instr_ind,
                        loc_ind,
                    });
                }
                LirNodeType::ToBlockEnd {
                    cond,
                    block_node_ind,
                    loc,
                    ..
                } => {
                    // let to_node = self.get_node(block_node_ind);
                    let loc_ind = loc_inds.get(&loc)?;
                    // let dif_stack_size = cur_node.stack_size - to_node.last_stack_size;
                    let dif_stack_size = jump_pops.get(&cur_node_ind).copied().unwrap_or(0); //google


                    let pop_envs = self.count_exited_envs(cur_node_ind, block_node_ind);
                    let cleanup_instrs = usize::from(dif_stack_size > 0) + pop_envs;


                    let jmp_cond = if
                        // dif_stack_size > 0
                        cleanup_instrs > 0
                    {
                        if cond != JmpCond::None {
                            let not_cond = cond.not();
                            // let instr_pos = to_u32(instructions.len() + 3, loc, "instruction")?;
                            let instr_pos = to_u32(instructions.len() + cleanup_instrs + 1, loc, "instruction")?;

                            instructions.push(Instruction::Jmp {
                                cond: not_cond,
                                instr_pos,
                                loc_ind,
                            });
                        }
                        for _ in 0..pop_envs {
                            instructions.push(Instruction::PopEnv { loc_ind });
                        }
                        if dif_stack_size > 0 {
                            let dif_stack_size = to_u16(dif_stack_size, loc, "stack_amount")?;
                            instructions.push(Instruction::StackPop {
                                amount: dif_stack_size,
                                loc_ind,
                            });
                        }
                        JmpCond::None
                    } else {
                        cond
                    };
                    block_to_ends
                        .entry(block_node_ind)
                        .or_default()
                        .push(instructions.len());
                    instructions.push(Instruction::Jmp {
                        cond:jmp_cond,
                        instr_pos: 0,
                        loc_ind,
                    });
                }
                LirNodeType::StackSwap { loc } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    instructions.push(Instruction::StackSwap { loc_ind });
                }
                LirNodeType::StackRotRight { loc } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    instructions.push(Instruction::StackRotRight { loc_ind });
                }
                LirNodeType::StackRotLeft { loc } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    instructions.push(Instruction::StackRotLeft { loc_ind });
                }
                LirNodeType::StackPush { loc } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    instructions.push(Instruction::StackPush { loc_ind });
                }
                LirNodeType::StackDup { loc } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    instructions.push(Instruction::StackDup { loc_ind });
                }
                LirNodeType::StackPop { amount, loc } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    let amount = to_u16(amount, loc, "stack_amount")?;
                    instructions.push(Instruction::StackPop { amount, loc_ind });
                }
                LirNodeType::ResultString { val, loc } => {
                    let x = symbol_inds.get(val, &loc)?;
                    instructions.push(Instruction::ResultSymbol(x));
                }
                LirNodeType::ResultBool(x) => {
                    instructions.push(Instruction::ResultBool(x));
                }
                LirNodeType::ResultInt(x) => {
                    instructions.push(Instruction::ResultInt(x));
                }
                LirNodeType::ResultFloat(x) => {
                    instructions.push(Instruction::ResultFloat(x));
                }
                LirNodeType::ResultNil => {
                    instructions.push(Instruction::ResultNil);
                }
                LirNodeType::ResultVoid => {
                    instructions.push(Instruction::ResultVoid);
                }
                LirNodeType::ResultVararg => {
                    instructions.push(Instruction::ResultVararg);
                }
                // LirNodeType::CallMethod {
                //     name,
                //     params_num,
                //     const_fallback,
                //     is_tail,
                //     loc,
                // } => {
                //     let loc_ind = loc_inds.get(&loc)?;
                //     let params_num = to_u16(params_num, loc, "params_num")?;
                //     let symbol_ind = symbol_inds.get(name, &loc)?;
                //     instructions.push(Instruction::CallMethod {
                //         params_num,
                //         const_fallback,
                //         is_tail,
                //         is_try: false,
                //         symbol_ind,
                //         loc_ind,
                //     });
                // }
                // LirNodeType::TryCallMethod {
                //     name,
                //     params_num,
                //     is_tail,
                //     loc,
                // } => {
                //     let loc_ind = loc_inds.get(&loc)?;
                //     let symbol_ind = symbol_inds.get(name, &loc)?;
                //     let params_num = to_u16(params_num, loc, "params_num")?;
                //     instructions.push(Instruction::CallMethod {
                //         params_num,
                //         const_fallback: false,
                //         is_tail,
                //         is_try: true,
                //         symbol_ind,
                //         loc_ind,
                //     });
                // }
                LirNodeType::CallResult {
                    params_num,
                    call_name,
                    is_tail,
                    loc,

                    use_method,
                    use_result,
                    throw_error,
                    pop_params,

                } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    // let call_name_ind = if let Some(call_name) = call_name {
                    //     Some(symbol_inds.get(call_name, &loc)?)
                    // } else {
                    //     None
                    // };
                    let call_name_ind = call_name
                        .map(|name| symbol_inds.get(name, &loc))
                        .transpose()?;
                    let params_num = to_u16(params_num, loc, "params_num")?;
                    instructions.push(Instruction::CallResult {
                        params_num,
                        is_tail,
                        call_name_ind,
                        loc_ind,
                        use_method,
                        use_result,
                        throw_error,
                        pop_params,
                    });
                }
                LirNodeType::Include { name, loc } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    let path_ind = include_inds.get(name, &loc)?;
                    instructions.push(Instruction::Include {
                        include_ind: path_ind,
                        loc_ind,
                    });
                }
                LirNodeType::DeclVar { .. } => {
                    // let parent_node = &self.nodes[cur_node.parent.unwrap()];
                    // if parent_node.local_refs[local_ind] {
                    //     let loc_ind = loc_inds.get(&loc)?;
                    //     let stack_ind = parent_node.local_stack_inds[local_ind];
                    //     let stack_offset = to_u16(cur_node.stack_size - stack_ind - 1, loc, "stack_offset")?;
                    //     instructions.push(Instruction::MakeStackVarRef { stack_offset, loc_ind });
                    // }
                }
                LirNodeType::GetVar {
                    var,
                    allow_undefined,
                    loc,
                } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    // if let Some((stack_offset, is_ref)) =
                    //     self.calc_var_stack_offset(var, cur_node.stack_size)
                    // {
                    //     let stack_offset = to_u16(stack_offset, loc, "stack_offset")?;
                    //     if is_ref {
                    //         instructions.push(Instruction::GetStackVarDeref {
                    //             stack_offset,
                    //             allow_undefined,
                    //             loc_ind,
                    //         });
                    //     } else {
                    //         instructions.push(Instruction::GetStackVar {
                    //             stack_offset,
                    //             allow_undefined,
                    //             loc_ind,
                    //         });
                    //     }
                    // } else if let LirAccessVar::Const{name} = var {
                    //     let symbol_ind = symbol_inds.get(name, &loc)?;
                    //     instructions.push(Instruction::GetConst {
                    //         symbol_ind,
                    //         loc_ind,
                    //         allow_undefined,
                    //     });
                    // } else {
                    //     panic!();
                    // }

                    match var {
                        LirAccessVar::Env { owner_node, slot_ind } => {
                            let (upvalues_depth, slot_ind) =
                                self.resolve_env_access(cur_node_ind, owner_node, slot_ind);
                            instructions.push(Instruction::GetEnvVar {
                                upvalues_depth: to_u16(upvalues_depth, loc, "upvalues_depth")?,
                                slot_ind: to_u16(slot_ind, loc, "slot_ind")?,
                                allow_undefined,
                                loc_ind,
                            });
                        }
                        LirAccessVar::Const { name } => {
                            let symbol_ind = symbol_inds.get(name, &loc)?;
                            instructions.push(Instruction::GetConst {
                                symbol_ind,
                                loc_ind,
                                allow_undefined,
                            });
                        }
                        _ => {
                            let stack_offset = self.calc_var_stack_offset(var, cur_node.stack_size).unwrap();
                            instructions.push(Instruction::GetStackVar {
                                stack_offset: to_u16(stack_offset, loc, "stack_offset")?,
                                allow_undefined,
                                loc_ind,
                            });
                        }
                    }

                }
                LirNodeType::SetVar {
                    var,
                    allow_void,
                    loc,
                } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    // let (stack_offset, is_ref) = self.calc_var_stack_offset(var, cur_node.stack_size).unwrap();
                    // let stack_offset = to_u16(stack_offset, loc, "stack_offset")?;

                    // if is_ref {
                    //     let init = matches!(var, LirAccessVar::Local { .. });
                    //     instructions.push(Instruction::SetStackVarDeref {
                    //         stack_offset,
                    //         init,
                    //         allow_void,
                    //         loc_ind,
                    //     });
                    // } else {
                    //     instructions.push(Instruction::SetStackVar {
                    //         stack_offset,
                    //         allow_void,
                    //         loc_ind,
                    //     });
                    // }

                    match var {
                        LirAccessVar::Env { owner_node, slot_ind } => {
                            let (upvalues_depth, slot_ind) =
                                self.resolve_env_access(cur_node_ind, owner_node, slot_ind);
                            instructions.push(Instruction::SetEnvVar {
                                upvalues_depth: to_u16(upvalues_depth, loc, "upvalues_depth")?,
                                slot_ind: to_u16(slot_ind, loc, "slot_ind")?,
                                allow_void,
                                loc_ind,
                            });
                        }
                        _ => {
                            let stack_offset = self.calc_var_stack_offset(var, cur_node.stack_size).unwrap();
                            instructions.push(Instruction::SetStackVar {
                                stack_offset: to_u16(stack_offset, loc, "stack_offset")?,
                                allow_void,
                                loc_ind,
                            });
                        }
                    }
                }
                LirNodeType::Goto {
                    cond,
                    label_node_ind,
                    loc,
                    ..
                } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    let label_node_ind = label_node_ind.unwrap();
                    let to_node = self.get_node(label_node_ind);
                    let to_stack_size = to_node.last_stack_size;
                    let skip_jmp_ind = if cond != JmpCond::None {
                        let ind = instructions.len();
                        instructions.push(Instruction::Jmp {
                            cond: cond.not(),
                            instr_pos: 0,
                            loc_ind,
                        });
                        Some(ind)
                    } else {
                        None
                    };
                    // if cur_node.stack_size > to_stack_size {
                    //     let dif_stack_size =
                    //         to_u16(cur_node.stack_size - to_stack_size, loc, "stack_amount")?;
                    //     instructions.push(Instruction::StackPop {
                    //         amount: dif_stack_size,
                    //         loc_ind,
                    //     });
                    // } else if to_stack_size > cur_node.stack_size {
                    //     let dif_stack_size =
                    //         to_u16(to_stack_size - cur_node.stack_size, loc, "stack_amount")?;
                    //     instructions.push(Instruction::StackLocals {
                    //         amount: dif_stack_size,
                    //         loc_ind,
                    //     });
                    // }
                    let dif_stack_size = jump_pops.get(&cur_node_ind).copied().unwrap_or(0); //google

                    // let Some(dif_stack_size) = cur_node.stack_size.checked_sub(to_stack_size) else {
                    //     return Err(LirCompileError {
                    //         loc,
                    //         error_type: LirCompileErrorType::GotoStackMismatch {
                    //             from: cur_node.stack_size,
                    //             to: to_stack_size,
                    //         },
                    //     });
                    // };

                    let label_scope_ind = self.nodes[label_node_ind].parent.unwrap();
                    let pop_envs = self.count_exited_envs(cur_node_ind, label_scope_ind);

                    for _ in 0..pop_envs {
                        instructions.push(Instruction::PopEnv { loc_ind });
                    }

                    if dif_stack_size > 0 {
                        let dif_stack_size = to_u16(dif_stack_size, loc, "stack_amount")?;
                        instructions.push(Instruction::StackPop {
                            amount: dif_stack_size,
                            loc_ind,
                        });
                    }

                    if let Some(decls) = goto_decls.get(&cur_node_ind) {
                        for &decl_var in decls {
                            if let Some(stack_offset) = self.calc_var_stack_offset(decl_var, to_stack_size)
                            {
                                let stack_offset = to_u16(stack_offset, loc, "stack_offset")?;
                                instructions.push(Instruction::ResultUndefined);
                                // if is_ref {
                                //     instructions.push(Instruction::SetStackVarDeref {
                                //         stack_offset,
                                //         init: true,
                                //         allow_void: false,
                                //         loc_ind,
                                //     });
                                // } else {
                                //     instructions.push(Instruction::SetStackVar {
                                //         stack_offset,
                                //         allow_void: false,
                                //         loc_ind,
                                //     });
                                // }
                                instructions.push(Instruction::SetStackVar {stack_offset, allow_void: false, loc_ind, });

                                // if is_ref {
                                //     instructions.push(Instruction::MakeStackVarRef { stack_offset, loc_ind, });
                                // }
                            }
                        }
                    }
                    let jmp_instr_ind = if cur_node_ind > label_node_ind {
                        *label_start_instr_inds.get(&label_node_ind).unwrap()
                    } else {
                        label_to_ends
                            .entry(label_node_ind)
                            .or_default()
                            .push(instructions.len());
                        0
                    };
                    let jmp_instr_ind = to_u32(jmp_instr_ind, loc, "instruction")?;
                    instructions.push(Instruction::Jmp {
                        // cond,
                        cond: JmpCond::None,
                        instr_pos: jmp_instr_ind,
                        loc_ind,
                    });
                    if let Some(skip_jmp_ind) = skip_jmp_ind {
                        let end_pos = to_u32(instructions.len(), loc, "instruction")?;
                        if let Instruction::Jmp { instr_pos, .. } = &mut instructions[skip_jmp_ind]
                        {
                            *instr_pos = end_pos;
                        }
                    }
                }
                LirNodeType::Label { .. } => {
                    label_start_instr_inds.insert(cur_node_ind, instructions.len());
                    if let Some(to_end_instr_inds) = label_to_ends.get(&cur_node_ind) {
                        let cur_instr_ind = to_u32(
                            instructions.len(),
                            self.node_loc(cur_node_ind),
                            "instruction",
                        )?;
                        for &to_end_instr_ind in to_end_instr_inds.iter() {
                            let Instruction::Jmp { instr_pos, .. } =
                                instructions.get_mut(to_end_instr_ind).unwrap()
                            else {
                                panic!("scriptlang, lir, expected Jmp instr");
                            };
                            *instr_pos = cur_instr_ind;
                        }
                    }
                }
                LirNodeType::ResolveMethod {
                    name,
                    params_num,
                    loc,
                } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    let symbol_ind = symbol_inds.get(name, &loc)?;
                    let params_num = to_u16(params_num, loc, "params_num")?;
                    instructions.push(Instruction::ResolveMethod {
                        symbol_ind,
                        params_num,
                        loc_ind,
                    });
                }
                LirNodeType::CopyResult { loc } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    instructions.push(Instruction::CopyResult { loc_ind });
                }
                LirNodeType::CopyStackOffset {
                    stack_offset,
                    check_method,
                    loc,
                } => {
                    let loc_ind = loc_inds.get(&loc)?;
                    let stack_offset = to_u16(stack_offset, loc, "stack_offset")?;
                    instructions.push(Instruction::CopyStackOffset {
                        stack_offset,
                        check_method,
                        loc_ind,
                    });
                }
            }
        }

        //google
        for chunk in instrs_stk.iter_mut() {
            Self::fold_call_result_pops(chunk);
            Self::thread_jumps(chunk);
        }

        // Flatten main + function instruction buffers and patch jump offsets
        let mut instructions = Vec::new();
        let main_instruct_len = to_u32(instrs_stk[0].len(), Loc::zero(), "main_instruct_len")?;
        instructions.append(&mut instrs_stk[0]);
        let mut functions = Vec::with_capacity(self.funcs.len());

        for (func_ind, func) in self.funcs.iter().enumerate() {
            let start_pos = instructions.len();
            let func_instrs = &mut instrs_stk[func_ind + 1];
            let instruct_len = func_instrs.len();
            for instr in func_instrs.iter_mut() {
                if let Instruction::Jmp { instr_pos, .. } = instr {
                    *instr_pos += start_pos as u32;
                }
            }
            let func_loc = self.node_loc(func.node_ind);
            let name_ind = if let Some(name) = func.name {
                Some(symbol_inds.get(name, &func_loc)?)
            } else {
                None
            };
            functions.push(BuildFunc {
                instruct_start_pos: to_u32(start_pos, func_loc, "instruct_start_pos")?,
                instruct_len: to_u32(instruct_len, func_loc, "instruct_len")?,
                // params_num: to_u16(func.params.len() + func.captures.len(), func_loc, "params_num")?,
                params_num: to_u16(func.params.len(), func_loc, "params_num")?,
                // params_num: to_u16(
                //     func.params.len() + usize::from(func.has_env),
                //     func_loc,
                //     "params_num",
                // )?,

                name_ind,
            });
            instructions.append(func_instrs);
        }

        Ok(Build {
            includes: include_inds.to_vec(),
            symbols: symbol_inds.to_vec(),
            instructions,
            functions,
            main_instruct_len,
            path: path.map(|p| normalize_rel_path(p).unwrap_or_else(|| p.to_path_buf())),
            version,
            src,
            locs: loc_inds.to_vec(),
        })
    }


    //google
    fn mark_tail_calls(&mut self) {
        let mut tail_blocks = Vec::new();
        for i in 0..self.funcs.len() {
            let func_node_ind = self.funcs[i].node_ind;
            tail_blocks.clear();
            tail_blocks.push(func_node_ind);
            self.mark_tail_in_node(func_node_ind, &mut tail_blocks);
        }
    }

    //google
    fn mark_tail_in_node(&mut self, node_ind: usize, tail_blocks: &mut Vec<usize>) {
        tail_blocks.push(node_ind);

        let len = self.get_node(node_ind).children.len();

        for i in 1..len {
            let c = self.get_node(node_ind).children[i];

            // let is_tail_jump = match self.get_node(c).node_type {
            //     LirNodeType::ToBlockEnd { cond: JmpCond::None, block_node_ind } => {
            //         tail_blocks.contains(&block_node_ind)
            //             || matches!(self.get_node(block_node_ind).node_type, LirNodeType::Block { label: Some("func") } )
            //     },
            //     // LirNodeType::Goto { cond: JmpCond::None,
            //     //     // label: "func",
            //     //     name:SymbolId::Named("func"),
            //     //     ..
            //     // } => true,
            //     _ => false,
            // };
            let is_tail_jump = match self.get_node(c).node_type {
                LirNodeType::ToBlockEnd { cond: JmpCond::None, block_node_ind, .. } => {
                    tail_blocks.contains(&block_node_ind) || self.is_at_func_end(block_node_ind)
                }
                LirNodeType::Goto { cond: JmpCond::None, label_node_ind: Some(label_ind), .. } => {
                    self.is_at_func_end(label_ind)
                }
                _ => false,
            };
            if is_tail_jump {
                let prev = self.get_node(node_ind).children[i - 1];
                self.mark_tail_target(prev, tail_blocks);
            }
        }

        let last_child = self.get_node(node_ind).children.iter().rev().copied().find(|&c| {
            !matches!(
                self.get_node(c).node_type,
                LirNodeType::ResultVoid | LirNodeType::StackPop{..}
            )
        });

        if let Some(last) = last_child {
            self.mark_tail_target(last, tail_blocks);
        }

        tail_blocks.pop();
    }

    //google
    fn is_at_func_end(&self, mut node_ind: usize) -> bool {
        while let Some(parent_ind) = self.get_node(node_ind).parent {
            let parent = self.get_node(parent_ind);
            let last_effective_child = parent.children.iter().rev().copied().find(|&c| {
                !matches!(
                    self.get_node(c).node_type,
                    LirNodeType::ResultVoid | LirNodeType::StackPop{..} | LirNodeType::Label { .. }
                )
            });
            if last_effective_child != Some(node_ind) {
                return false;
            }
            if matches!(parent.node_type, LirNodeType::Function { .. }) {
                return true;
            }
            node_ind = parent_ind;
        }
        false
    }

    //google
    fn mark_tail_target(&mut self, target_ind: usize, tail_blocks: &mut Vec<usize>) {
        match &mut self.get_node_mut(target_ind).node_type {
            // LirNodeType::CallMethod { is_tail, .. }
            // | LirNodeType::TryCallMethod { is_tail, .. }
            | LirNodeType::CallResult { is_tail,.. } //pop_params:true,
            // | LirNodeType::CallVarOrMethod { is_tail, .. }
            // | LirNodeType::GetVarOrCallMethod { is_tail, .. }
            => {
                *is_tail = true;
            }
            LirNodeType::Block { .. } => {
                self.mark_tail_in_node(target_ind, tail_blocks);
            }
            _ => {}
        }
    }


    //google
    fn node_loc(&self, node_ind: usize) -> Loc {
        let node = self.get_node(node_ind);
        match node.node_type {
            LirNodeType::Function { loc, .. }
            | LirNodeType::ToBlockStart { loc, .. }
            | LirNodeType::ToBlockEnd { loc, .. }
            | LirNodeType::Goto { loc, .. }
            | LirNodeType::Label { loc, .. }
            | LirNodeType::ResultString{loc,..}
            | LirNodeType::StackSwap{loc}
            | LirNodeType::StackRotRight{loc}
            | LirNodeType::StackRotLeft{loc}
            | LirNodeType::StackPush{loc}
            | LirNodeType::StackDup{loc}
            | LirNodeType::StackPop{loc,..}
            // | LirNodeType::CallMethod { loc, .. }
            // | LirNodeType::TryCallMethod { loc, .. }
            | LirNodeType::CallResult { loc, .. }
            | LirNodeType::Include{loc,..}
            | LirNodeType::GetVar { loc, .. }
            | LirNodeType::SetVar { loc, .. }

            | LirNodeType::DeclVar { loc,.. }
            | LirNodeType::ResolveMethod { loc, .. }
            | LirNodeType::CopyResult { loc }
            | LirNodeType::CopyStackOffset { loc, .. }
            => loc,
            LirNodeType::Block { loc,.. } => node
                .children
                .last()
                .map(|&c| self.node_loc(c))
                .unwrap_or(loc),
            _ => Loc::zero(),
        }
    }

    //google
    pub fn resolve_method(
        &mut self,
        name: &'a str,
        params_num: usize,
        loc: Loc,
    )  {
        // if self.body_stack_pushed_num(self.body_node_ind) < params_num {
        //     return Err(LirError::NotEnoughParamsOnStack);
        // }
        self.add_next(LirNodeType::ResolveMethod {
            name,
            params_num,
            loc,
        });

    }

    //google
    pub fn copy_result(&mut self, loc: Loc) {
        self.add_next(LirNodeType::CopyResult { loc });
    }

    //google
    pub fn copy_stack_offset(
        &mut self,
        stack_offset: usize,
        check_method: bool,
        loc: Loc,
    )  {
        // if self.body_stack_pushed_num(self.body_node_ind) <= stack_offset {
        //     return Err(LirError::NotEnoughParamsOnStack);
        // }
        self.add_next(LirNodeType::CopyStackOffset {
            stack_offset,
            check_method,
            loc,
        });

    }

    //google
    pub fn call_resolved_method(
        &mut self,
        name: &'a str,
        params_num: usize,
        pop_params: bool,
        loc: Loc,
    )  {
        // if self.body_stack_pushed_num(self.body_node_ind) < params_num {
        //     return Err(LirError::NotEnoughParamsOnStack);
        // }

        // self.block_start(None, loc);
        for offset in 0..params_num {
            self.copy_stack_offset(offset, true, loc);
        }
        self.add_next(LirNodeType::CallResult {
            params_num,
            call_name: Some(name),
            is_tail: false,
            // is_try: false,
            use_method: true,
            use_result: false,
            throw_error: true,
            loc,
            pop_params,
        });

        // if pop_params {
        //     self.last_node_mut().stack_pushed_num -= params_num;

        // }
        // self.block_end()?;

    }



    //google (all below)

    /// Computes `last_stack_size`, `stack_size`, `stack_pushed_num`, and `local_stack_inds`
    /// for all reachable nodes via forward CFG propagation, while validating stack balance
    /// across blocks, labels, and gotos.
    ///
    /// Returns `jump_pops`: `node_ind -> amount` of values to pop before jumping for
    /// `Goto`, `ToBlockStart`, and `ToBlockEnd` nodes.
    fn analyze_stack(&mut self) ->
        // Result<HashMap<usize, usize>, LirCompileError>
        Result<(HashMap<usize, usize>, Vec<bool>), LirCompileError>
        {

        // Assign parameter and capture stack indices for every function.
        // for func in &mut self.funcs {
        //     let params_num = func.params.len();
        //     let captures_num = func.captures.len();
        //     for (capture_ind, capture) in func.captures.iter_mut().enumerate() {
        //         capture.stack_ind = capture_ind;
        //     }
        //     for (param_ind, param) in func.params.iter_mut().enumerate() {
        //         param.stack_ind = captures_num + params_num - param_ind - 1;
        //     }
        // }
        for func in &mut self.funcs {
            let params_num = func.params.len();
            for (param_ind, param) in func.params.iter_mut().enumerate() {
                param.stack_ind = params_num - param_ind - 1;
            }
            // // for (capture_ind, capture) in func.captures.iter_mut().enumerate() {
            // //     capture.stack_ind = params_num + capture_ind;
            // // }
            // if func.has_env {
            //     func.env_stack_ind = params_num;
            // }
        }

        let mut entry_states: Vec<Option<StackState>> = vec![None; self.nodes.len()];
        let mut exit_states: Vec<Option<StackState>> = vec![None; self.nodes.len()];
        let mut func_outer_states: HashMap<usize, StackState> = HashMap::new();
        let mut jump_pops: HashMap<usize, usize> = HashMap::new();

        // Collect all entry roots: top-level Root (0) + every Function node.
        let mut entry_nodes = Vec::with_capacity(1 + self.funcs.len());
        entry_nodes.push(0);
        for func in &self.funcs {
            entry_nodes.push(func.node_ind);
        }

        for entry_ind in entry_nodes {
            let init_locals = match self.nodes[entry_ind].node_type {
                LirNodeType::Root => self.nodes[entry_ind].local_refs.len(),
                LirNodeType::Function { func_ind, .. } => {
                    // let func = &self.funcs[func_ind];
                    // // func.params.len() + func.captures.len() + self.nodes[entry_ind].local_refs.len()
                    // func.params.len() + usize::from(func.has_env) + self.nodes[entry_ind].local_refs.len()

                    self.funcs[func_ind].params.len() + self.nodes[entry_ind].local_refs.len()

                }
                _ => unreachable!(),
            };

            let init_state = StackState {
                locals: init_locals,
                pushed: 0,
            };

            entry_states[entry_ind] = Some(init_state);
            self.assign_local_inds(entry_ind, init_locals - self.nodes[entry_ind].local_refs.len());

            let mut worklist = VecDeque::new();
            if let Some(&first_child) = self.nodes[entry_ind].children.first() {
                self.propagate_to_node(
                    first_child,
                    init_state,
                    None,
                    &mut entry_states,
                    &mut jump_pops,
                    &mut worklist,
                )?;
            } else {
                exit_states[entry_ind] = Some(StackState { locals: 0, pushed: 0 });
            }

            while let Some(node_ind) = worklist.pop_front() {
                let in_state = entry_states[node_ind].unwrap();
                let loc = self.node_loc(node_ind);
                let node_type = self.nodes[node_ind].node_type;

                match node_type {
                    LirNodeType::Root | LirNodeType::Function { .. }
                    => {
                        if let LirNodeType::Function { .. }=node_type {
                            func_outer_states.insert(node_ind, in_state);
                        }
                        // Nested Function inside Root/Function acts as a single expression
                        // that evaluates to a closure value in the outer scope (no stack change).
                        exit_states[node_ind] = Some(in_state);
                        self.advance_after_node(
                            node_ind,
                            in_state,
                            &mut entry_states,
                            &mut exit_states,
                            &mut jump_pops,
                            &mut worklist,
                        )?;
                    }


                    LirNodeType::Block { .. } => {
                        let local_base = in_state.total();
                        let block_locals = self.nodes[node_ind].local_refs.len();
                        self.assign_local_inds(node_ind, local_base);

                        let body_state = StackState {
                            locals: local_base + block_locals,
                            pushed: 0,
                        };

                        if let Some(&first_child) = self.nodes[node_ind].children.first() {
                            self.propagate_to_node(
                                first_child,
                                body_state,
                                None,
                                &mut entry_states,
                                &mut jump_pops,
                                &mut worklist,
                            )?;
                        } else {
                            // Empty block exits immediately with `in_state`.
                            exit_states[node_ind] = Some(in_state);
                            self.advance_after_node(
                                node_ind,
                                in_state,
                                &mut entry_states,
                                &mut exit_states,
                                &mut jump_pops,
                                &mut worklist,
                            )?;
                        }
                    }

                    LirNodeType::ToBlockStart {
                        cond,
                        block_node_ind,
                        pop_params,
                        ..
                    } => {
                        if in_state.pushed < pop_params {
                            return Err(LirCompileError {
                                loc,
                                error_type: LirCompileErrorType::NotEnoughParamsOnStack {
                                    required: pop_params,
                                    actual: in_state.pushed,
                                },
                            });
                        }
                        let jump_state = StackState {
                            locals: in_state.locals,
                            pushed: in_state.pushed - pop_params,
                        };
                        let first_child = self.nodes[block_node_ind].children[0];
                        self.propagate_to_node(
                            first_child,
                            jump_state,
                            Some((node_ind, loc, false, pop_params)),
                            &mut entry_states,
                            &mut jump_pops,
                            &mut worklist,
                        )?;

                        if cond != JmpCond::None {
                            exit_states[node_ind] = Some(in_state);
                            self.advance_after_node(
                                node_ind,
                                in_state,
                                &mut entry_states,
                                &mut exit_states,
                                &mut jump_pops,
                                &mut worklist,
                            )?;
                        }
                    }

                    LirNodeType::ToBlockEnd {
                        cond,
                        block_node_ind,
                        pop_params,
                        ..
                    } => {
                        if in_state.pushed < pop_params {
                            return Err(LirCompileError {
                                loc,
                                error_type: LirCompileErrorType::NotEnoughParamsOnStack {
                                    required: pop_params,
                                    actual: in_state.pushed,
                                },
                            });
                        }
                        let post_pop_pushed = in_state.pushed - pop_params;
                        let block_outer_state = entry_states[block_node_ind].unwrap();

                        if post_pop_pushed != 0 {
                            return Err(LirCompileError {
                                loc,
                                error_type: LirCompileErrorType::BlockToWithStack {
                                    pushed: post_pop_pushed,
                                },
                            });
                        }

                        // let dif_locals = in_state.locals - block_outer_state.locals;
                        let dif_locals = in_state.locals - block_outer_state.total();

                        let total_pop = pop_params + dif_locals;
                        if total_pop > 0 {
                            jump_pops.insert(node_ind, total_pop);
                        }

                        if let Some(prev_exit) = exit_states[block_node_ind] {
                            debug_assert_eq!(prev_exit, block_outer_state);
                        } else {
                            exit_states[block_node_ind] = Some(block_outer_state);
                            self.advance_after_node(
                                block_node_ind,
                                block_outer_state,
                                &mut entry_states,
                                &mut exit_states,
                                &mut jump_pops,
                                &mut worklist,
                            )?;
                        }

                        if cond != JmpCond::None {
                            exit_states[node_ind] = Some(in_state);
                            self.advance_after_node(
                                node_ind,
                                in_state,
                                &mut entry_states,
                                &mut exit_states,
                                &mut jump_pops,
                                &mut worklist,
                            )?;
                        }
                    }

                    LirNodeType::Goto {
                        cond,
                        label_node_ind: Some(label_ind),
                        pop_params,
                        ..
                    } => {
                        if in_state.pushed < pop_params {
                            return Err(LirCompileError {
                                loc,
                                error_type: LirCompileErrorType::NotEnoughParamsOnStack {
                                    required: pop_params,
                                    actual: in_state.pushed,
                                },
                            });
                        }

                        let post_pop_pushed = in_state.pushed - pop_params;
                        let label_scope_ind = self.nodes[label_ind].parent.unwrap();
                        let target_locals = self.scope_body_locals(label_scope_ind, &entry_states);

                        if in_state.locals != target_locals && post_pop_pushed != 0 {
                            return Err(LirCompileError {
                                loc,
                                error_type: LirCompileErrorType::GotoCrossBlockWithStack {
                                    pushed: post_pop_pushed,
                                },
                            });
                        }

                        let jump_state = StackState {
                            locals: target_locals,
                            pushed: post_pop_pushed,
                        };

                        self.propagate_to_node(
                            label_ind,
                            jump_state,
                            Some((node_ind, loc, true, pop_params)),
                            &mut entry_states,
                            &mut jump_pops,
                            &mut worklist,
                        )?;

                        let dif_locals = in_state.locals.saturating_sub(target_locals);
                        let total_pop = pop_params + dif_locals;
                        if total_pop > 0 {
                            jump_pops.insert(node_ind, total_pop);
                        }

                        if cond != JmpCond::None {
                            exit_states[node_ind] = Some(in_state);
                            self.advance_after_node(
                                node_ind,
                                in_state,
                                &mut entry_states,
                                &mut exit_states,
                                &mut jump_pops,
                                &mut worklist,
                            )?;
                        }
                    }


                    LirNodeType::Goto {
                        label_node_ind: None,
                        ..
                    } => unreachable!("calc_labels_gotos must run before analyze_stack"),

                    _ => {
                        let out_state = self.step_stack_state(node_type, in_state, loc)?;
                        exit_states[node_ind] = Some(out_state);
                        self.advance_after_node(
                            node_ind,
                            out_state,
                            &mut entry_states,
                            &mut exit_states,
                            &mut jump_pops,
                            &mut worklist,
                        )?;
                    }
                }
            }
        }

        // Write computed values back onto LirNode fields so bytecode emission
        // and mark_tail_calls() work seamlessly.
        // for node_ind in 0..self.nodes.len() {
        //     let entry = entry_states[node_ind].unwrap_or(StackState {
        //         locals: 0,
        //         pushed: 0,
        //     });
        //     let exit = exit_states[node_ind].unwrap_or(entry);
        //     let node = &mut self.nodes[node_ind];
        //     node.last_stack_size = entry.total();
        //     node.stack_size = exit.total();
        //     // node.stack_pushed_num = exit.pushed;
        // }
        for node_ind in 0..self.nodes.len() {
            let (entry, exit) = if let Some(&outer) = func_outer_states.get(&node_ind) {
                (outer, outer)
            } else {
                let e = entry_states[node_ind].unwrap_or(StackState { locals: 0, pushed: 0 });
                let x = exit_states[node_ind].unwrap_or(e);
                (e, x)
            };
            let node = &mut self.nodes[node_ind];
            node.last_stack_size = entry.total();
            node.stack_size = exit.total();
        }


        // Ok(jump_pops)
        let reachable: Vec<bool> = entry_states.iter().map(|s| s.is_some()).collect();

        Ok((jump_pops, reachable))

    }

    fn assign_local_inds(&mut self, scope_node_ind: usize, local_base: usize) {
        let node = &mut self.nodes[scope_node_ind];
        for (local_ind, stack_ind) in node.local_stack_inds.iter_mut().enumerate() {
            *stack_ind = local_base + local_ind;
        }
    }

    fn step_stack_state(
        &self,
        node_type: LirNodeType<'a>,
        mut state: StackState,
        loc: Loc,
    ) -> Result<StackState, LirCompileError> {
        let require_pushed = |actual: usize, required: usize| -> Result<(), LirCompileError> {
            if actual < required {
                Err(LirCompileError {
                    loc,
                    error_type: LirCompileErrorType::NotEnoughParamsOnStack { required, actual },
                })
            } else {
                Ok(())
            }
        };

        match node_type {
            LirNodeType::StackPush { .. } => {
                state.pushed += 1;
            }
            LirNodeType::StackDup { .. } => {
                require_pushed(state.pushed, 1)?;
                state.pushed += 1;
            }
            LirNodeType::StackPop { amount, .. } => {
                if state.pushed == 0 {
                    return Err(LirCompileError {
                        loc,
                        error_type: LirCompileErrorType::StackSizeAlreadyZero,
                    });
                }
                require_pushed(state.pushed, amount)?;
                state.pushed -= amount;
            }
            LirNodeType::StackSwap { .. } => {
                require_pushed(state.pushed, 2)?;
            }
            LirNodeType::StackRotRight { .. } | LirNodeType::StackRotLeft { .. } => {
                require_pushed(state.pushed, 3)?;
            }
            LirNodeType::ResolveMethod { params_num, .. } => {
                require_pushed(state.pushed, params_num)?;
            }
            LirNodeType::CopyStackOffset { stack_offset, .. } => {
                require_pushed(state.pushed, stack_offset + 1)?;
            }
            LirNodeType::CallResult {
                params_num,
                pop_params,
                ..
            } => {
                require_pushed(state.pushed, params_num)?;
                if pop_params {
                    state.pushed -= params_num;
                }
            }
            _ => {}
        }

        Ok(state)
    }

    /// Propagates `incoming` stack state into `target_ind`.
    /// `jump_info`: `Some((jump_node_ind, loc, is_goto))` when arriving via a jump,
    /// or `None` when arriving via sequential fallthrough.
    fn propagate_to_node(
        &self,
        target_ind: usize,
        incoming: StackState,
        jump_info: Option<(usize, Loc, bool, usize)>, // (jump_node_ind, loc, is_goto, pop_params)
        entry_states: &mut [Option<StackState>],
        jump_pops: &mut HashMap<usize, usize>,
        worklist: &mut VecDeque<usize>,
    ) -> Result<(), LirCompileError> {
        let Some(existing) = entry_states[target_ind] else {
            entry_states[target_ind] = Some(incoming);
            if let Some((jump_node_ind, _, _, pop_params)) = jump_info {
                if pop_params > 0 {
                    jump_pops.insert(jump_node_ind, pop_params);
                }
            }
            worklist.push_back(target_ind);
            return Ok(());
        };

        if incoming.locals != existing.locals {
            if incoming.pushed != 0 || existing.pushed != 0 {
                let (loc, is_goto) = jump_info
                    .map(|(_, l, g, _)| (l, g))
                    .unwrap_or_else(|| (self.node_loc(target_ind), true));
                let pushed = incoming.pushed.max(existing.pushed);
                return Err(LirCompileError {
                    loc,
                    error_type: if is_goto {
                        LirCompileErrorType::GotoCrossBlockWithStack { pushed }
                    } else {
                        LirCompileErrorType::BlockToWithStack { pushed }
                    },
                });
            }
            let dif_locals = incoming.locals.saturating_sub(existing.locals);
            let pop_params = jump_info.map(|(_, _, _, p)| p).unwrap_or(0);
            if dif_locals + pop_params > 0 {
                if let Some((jump_node_ind, ..)) = jump_info {
                    jump_pops.insert(jump_node_ind, dif_locals + pop_params);
                }
            }
            return Ok(());
        }

        // Same lexical scope: `incoming.pushed` must match `existing.pushed` exactly
        // because any intentional operand pop was already specified via `pop_params`.
        if incoming.pushed != existing.pushed {
            let loc = jump_info
                .map(|(_, l, _, _)| l)
                .unwrap_or_else(|| self.node_loc(target_ind));
            return Err(LirCompileError {
                loc,
                error_type: if incoming.pushed < existing.pushed {
                    LirCompileErrorType::GotoStackUnderflow {
                        min_pushed: incoming.pushed,
                        label_pushed: existing.pushed,
                    }
                } else {
                    LirCompileErrorType::GotoStackMismatch {
                        from: incoming.total(),
                        to: existing.total(),
                    }
                },
            });
        }

        if let Some((jump_node_ind, _, _, pop_params)) = jump_info {
            if pop_params > 0 {
                jump_pops.insert(jump_node_ind, pop_params);
            }
        }

        Ok(())
    }


    /// Advances control flow from `node_ind` (which just finished with `out_state`)
    /// to its next sibling, or exits its enclosing `Block` / `Function` / `Root`.
    fn advance_after_node(
        &self,
        mut node_ind: usize,
        mut out_state: StackState,
        entry_states: &mut [Option<StackState>],
        exit_states: &mut [Option<StackState>],
        jump_pops: &mut HashMap<usize, usize>,
        worklist: &mut VecDeque<usize>,
    ) -> Result<(), LirCompileError> {
        loop {
            let node = &self.nodes[node_ind];
            let Some(parent_ind) = node.parent else {
                // Reached Root exit.
                if out_state.pushed != 0 {
                    return Err(LirCompileError {
                        loc: self.node_loc(node_ind),
                        error_type: LirCompileErrorType::PushValuesNotZero(out_state.pushed),
                    });
                }
                exit_states[node_ind] = Some(StackState {
                    locals: 0,
                    pushed: 0,
                });
                return Ok(());
            };

            let parent = &self.nodes[parent_ind];
            if node.child_ind + 1 < parent.children.len() {
                let next_sib = parent.children[node.child_ind + 1];
                return self.propagate_to_node(
                    next_sib,
                    out_state,
                    None,
                    entry_states,
                    jump_pops,
                    worklist,
                );
            }

            // Last child of `parent_ind` finished -> exit `parent_ind`.
            if out_state.pushed != 0 {
                return Err(LirCompileError {
                    loc: self.node_loc(node_ind),
                    error_type: LirCompileErrorType::PushValuesNotZero(out_state.pushed),
                });
            }

            match parent.node_type {
                LirNodeType::Block { .. } => {
                    let block_outer = entry_states[parent_ind].unwrap();
                    if let Some(prev_exit) = exit_states[parent_ind] {
                        debug_assert_eq!(prev_exit, block_outer);
                        return Ok(());
                    }
                    exit_states[parent_ind] = Some(block_outer);
                    out_state = block_outer;
                    node_ind = parent_ind;
                }
                LirNodeType::Function { .. } | LirNodeType::Root => {
                    exit_states[parent_ind] = Some(StackState {
                        locals: 0,
                        pushed: 0,
                    });
                    return Ok(());
                }
                _ => unreachable!(),
            }
        }
    }
    fn fold_call_result_pops(instrs: &mut Vec<Instruction>) {
        if instrs.is_empty() {
            return;
        }

        // 1. Mark every instruction index that is the target of a local Jmp.
        let mut is_jmp_target = vec![false; instrs.len() + 1];
        for instr in instrs.iter() {
            if let Instruction::Jmp { instr_pos, .. } = *instr {
                let target = instr_pos as usize;
                if target < is_jmp_target.len() {
                    is_jmp_target[target] = true;
                }
            }
        }

        // 2. Fold adjacent (CallResult { pop_params: false }, StackPop) pairs
        //    and record old_index -> new_index for jump remapping.
        let mut new_instrs = Vec::with_capacity(instrs.len());
        let mut old_to_new = vec![0u32; instrs.len() + 1];
        let mut i = 0;

        while i < instrs.len() {
            old_to_new[i] = new_instrs.len() as u32;

            if i + 1 < instrs.len() && !is_jmp_target[i + 1] {
                if let (
                    Instruction::CallResult {
                        params_num,
                        call_name_ind,
                        is_tail,
                        loc_ind,
                        pop_params: false,
                        use_method,
                        use_result,
                        throw_error,
                    },
                    Instruction::StackPop {
                        amount,
                        loc_ind: pop_loc_ind,
                    },
                ) = (instrs[i], instrs[i + 1])
                {
                    if amount == params_num {
                        // Exact match: fold pop into CallResult and drop StackPop.
                        new_instrs.push(Instruction::CallResult {
                            params_num,
                            call_name_ind,
                            is_tail,
                            loc_ind,
                            pop_params: true,
                            use_method,
                            use_result,
                            throw_error,
                        });
                        old_to_new[i + 1] = new_instrs.len() as u32;
                        i += 2;
                        continue;
                    } else if amount > params_num {
                        // Partial match: fold params_num into CallResult, keep remainder.
                        // Extra values still need popping after the call, so `is_tail` must be false.
                        new_instrs.push(Instruction::CallResult {
                            params_num,
                            call_name_ind,
                            is_tail: false,
                            loc_ind,
                            pop_params: true,
                            use_method,
                            use_result,
                            throw_error,
                        });
                        old_to_new[i + 1] = new_instrs.len() as u32;
                        new_instrs.push(Instruction::StackPop {
                            amount: amount - params_num,
                            loc_ind: pop_loc_ind,
                        });
                        i += 2;
                        continue;
                    }
                }
            }

            // Guard: if a CallResult still has `pop_params == false` with `params_num > 0`,
            // it cannot safely execute as a tail call without leaking stack arguments.
            let mut instr = instrs[i];
            if let Instruction::CallResult {
                pop_params: false,
                params_num,
                ref mut is_tail,
                ..
            } = instr
            {
                if params_num > 0 {
                    *is_tail = false;
                }
            }

            new_instrs.push(instr);
            i += 1;
        }

        old_to_new[instrs.len()] = new_instrs.len() as u32;

        // 3. Remap local 0-based jump targets within this chunk.
        for instr in new_instrs.iter_mut() {
            if let Instruction::Jmp { instr_pos, .. } = instr {
                *instr_pos = old_to_new[*instr_pos as usize];
            }
        }

        *instrs = new_instrs;
    }
    fn thread_jumps(instrs: &mut Vec<Instruction>) {
        if instrs.is_empty() {
            return;
        }

        // 1. Thread jump chains: if a Jmp lands on an unconditional Jmp (or a Jmp
        //    with the identical JmpCond), redirect it directly to the final target.
        let len = instrs.len();
        for i in 0..len {
            let Instruction::Jmp { cond, mut instr_pos, .. } = instrs[i] else {
                continue;
            };

            let mut steps = 0;
            while (instr_pos as usize) < len && steps < len {
                match instrs[instr_pos as usize] {
                    Instruction::Jmp {
                        cond: target_cond,
                        instr_pos: next_pos,
                        ..
                    } if target_cond == JmpCond::None || target_cond == cond => {
                        if next_pos == instr_pos {
                            break; // self-loop guard
                        }
                        instr_pos = next_pos;
                        steps += 1;
                    }
                    _ => break,
                }
            }

            if let Instruction::Jmp {
                instr_pos: ref mut pos,
                ..
            } = instrs[i]
            {
                *pos = instr_pos;
            }
        }

        // 2. Remove redundant fallthrough jumps (`Jmp` whose target is `i + 1`)
        //    and remap remaining jump offsets.
        let mut new_instrs = Vec::with_capacity(len);
        let mut old_to_new = vec![0u32; len + 1];

        for (i, &instr) in instrs.iter().enumerate() {
            old_to_new[i] = new_instrs.len() as u32;
            if let Instruction::Jmp { instr_pos, .. } = instr {
                if instr_pos as usize == i + 1 {
                    continue;
                }
            }
            new_instrs.push(instr);
        }
        old_to_new[len] = new_instrs.len() as u32;

        for instr in new_instrs.iter_mut() {
            if let Instruction::Jmp { instr_pos, .. } = instr {
                *instr_pos = old_to_new[*instr_pos as usize];
            }
        }

        *instrs = new_instrs;
    }
    fn scope_body_locals(
        &self,
        scope_ind: usize,
        entry_states: &[Option<StackState>],
    ) -> usize {
        let scope_entry = entry_states[scope_ind].unwrap();
        let scope_node = &self.nodes[scope_ind];
        match scope_node.node_type {
            LirNodeType::Root | LirNodeType::Function { .. } => scope_entry.locals,
            LirNodeType::Block { .. } => scope_entry.total() + scope_node.local_refs.len(),
            _ => unreachable!(),
        }
    }
    /// Reserves 1 hidden local slot (`local_ind`) on every lexical node
    /// that owns at least one captured variable (`slots_num > 0`).
    pub fn init_envs(&mut self, node_env_slots: &HashMap<usize, usize>) {
        for (&node_ind, &slots_num) in node_env_slots {
            if slots_num > 0 {
                let node = &mut self.nodes[node_ind];
                // let local_ind = node.local_refs.len();
                // node.local_refs.push(false);
                // node.local_stack_inds.push(0);
                node.env_slots_num = slots_num;
                // node.env_local_ind = Some(local_ind);
            }
        }
    }

    // /// Finds the stack_ind and owning node_ind of the nearest active Env
    // /// visible inside `from_node_ind` (including `from_node_ind` itself).
    // fn find_active_env(&self, mut cur: usize) -> Option<(usize, usize)> {
    //     loop {
    //         let node = &self.nodes[cur];
    //         if let Some(local_ind) = node.env_local_ind {
    //             return Some((node.local_stack_inds[local_ind], cur));
    //         }
    //         if let LirNodeType::Function { func_ind, .. } = node.node_type {
    //             let func = &self.funcs[func_ind];
    //             if func.has_env {
    //                 return Some((func.env_stack_ind, cur));
    //             }
    //         }
    //         cur = node.parent?;
    //     }
    // }

    // /// Finds the stack_ind of the active Env visible *outside* `node_ind`
    // /// (used as `parent_offset` when `node_ind` creates a new Env, or when
    // /// creating a closure at `node_ind`).
    // fn find_parent_env_stack_ind(&self, node_ind: usize) -> Option<usize> {
    //     let parent = self.nodes[node_ind].parent?;
    //     self.find_active_env(parent).map(|(stack_ind, _)| stack_ind)
    // }

    /// Returns true if any strict ancestor of `node_ind` has an active `Env`
    /// (either via `env_slots_num > 0` or an enclosing function's `has_env`).
    fn has_parent_env(&self, mut cur: usize) -> bool {
        while let Some(parent) = self.nodes[cur].parent {
            let pnode = &self.nodes[parent];
            if pnode.env_slots_num > 0 {
                return true;
            }
            if let LirNodeType::Function { func_ind, .. } = pnode.node_type {
                if self.funcs[func_ind].has_env {
                    return true;
                }
            }
            cur = parent;
        }
        false
    }
    /// Computes `(upvalues_depth, slot_ind)` from `access_node_ind` to `owner_node`
    /// by counting intermediate lexical nodes that pushed an `Env` onto `state.envs`.
    fn resolve_env_access(
        &self,
        mut cur_node: usize,
        owner_node: usize,
        slot_ind: usize,
    ) -> (usize, usize) {
        let mut upvalues_depth = 0;
        while cur_node != owner_node {
            if self.nodes[cur_node].env_slots_num > 0 {
                upvalues_depth += 1;
            }
            cur_node = self.nodes[cur_node].parent.unwrap();
        }
        (upvalues_depth, slot_ind)
    }
    /// Counts how many `Block` nodes strictly inside `target_scope_ind`
    /// (from `from_node_ind` up to `target_scope_ind`) allocated an `Env`.
    fn count_exited_envs(&self, mut cur: usize, target_scope_ind: usize) -> usize {
        let mut count = 0;
        while cur != target_scope_ind {
            if self.nodes[cur].env_slots_num > 0 {
                count += 1;
            }
            cur = self.nodes[cur].parent.unwrap();
        }
        count
    }

}
