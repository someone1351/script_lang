use super::{HirAccessStep, HirExpr, VarId};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScopeId(pub usize);


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarStorage {
    None,
    Local { node_ind: usize, local_ind: usize },
    Param { func_ind: usize, param_ind: usize },
    // Capture { func_ind: usize, capture_ind: usize },

    // Variable lives in an Env allocated at `owner_node` at `slot_ind`.
    // (When accessed from `cur_node`, `upvalues_depth` is computed via `HirResolution::upvalues_depth`)
    Env { owner_scope: ScopeId, slot_ind: usize },
}

// #[derive(Debug, Clone, Copy)]
// pub struct ResolvedCapture {
//     pub source: VarStorage,
//     pub is_ref: bool,
// }

#[derive(Debug, Clone, Copy)]
pub struct ResolvedVar {
    pub storage: VarStorage,
    // pub is_ref: bool,

    // If a captured Param is copied into its function's Env at entry, keep its param_ind
    pub param_source: Option<(usize, usize)>,
}

#[derive(Debug, Clone, Default)]
pub struct ResolvedFunc {
    // pub captures: Vec<ResolvedCapture>,
    // pub capture_vars: Vec<VarId>,
    // pub param_is_ref: Vec<bool>,

    // True if this function accesses ANY variable from an outer Env (i.e., needs an incoming Env slot)
    pub has_env: bool,
    // The inner body node_ind where this function's params/locals live
    // pub body_node_ind: usize,
}

#[derive(Debug, Clone, Default)]
pub struct HirResolution {
    pub vars: HashMap<VarId, ResolvedVar>,
    pub funcs: Vec<ResolvedFunc>,
    // /// For each simulated `LirNode` (`node_ind`), whether each local slot (`local_ind`) needs `MakeStackVarRef`.
    // pub node_local_refs: HashMap<usize, Vec<bool>>,

    pub next_label_id: usize,


    // node_ind -> number of Env slots to allocate on entry (0 means no MakeEnv needed!)
    // pub node_env_slots: HashMap<usize, usize>,
    pub node_env_slots: HashMap<ScopeId, usize>,
    // // node_ind -> lexical parent node_ind (for walking up to active Envs)
    // pub node_parents: HashMap<usize, usize>,

}

// impl HirResolution {
//     // /// Returns true if `node_ind` allocates its own Env at entry.
//     // pub fn node_has_env(&self, node_ind: usize) -> bool {
//     //     self.node_env_slots.get(&node_ind).copied().unwrap_or(0) > 0
//     // }

//     // /// Finds the nearest active Env node visible at `from_node` (including `from_node` itself).
//     // pub fn nearest_env_node(&self, mut cur: usize) -> Option<usize> {
//     //     loop {
//     //         if self.node_has_env(cur) {
//     //             return Some(cur);
//     //         }
//     //         cur = *self.node_parents.get(&cur)?;
//     //     }
//     // }

//     // /// Computes `upvalues_depth` from `access_node` to `target_env_node`
//     // /// by counting intermediate nodes that actually allocated an Env.
//     // pub fn upvalues_depth(&self, mut cur: usize, target_env_node: usize) -> u16 {
//     //     let mut depth = 0u16;
//     //     while cur != target_env_node {
//     //         if self.node_has_env(cur) {
//     //             depth += 1;
//     //         }
//     //         cur = self.node_parents[&cur];
//     //     }
//     //     depth
//     // }
// }


#[derive(Debug, Clone, Copy)]
enum VarOrigin {
    Param {
        func_ind: usize, param_ind: usize,
        // body_node_ind: usize,
        body_scope: ScopeId,
    },
    Local { node_ind: usize, local_ind: usize },
}

struct VarMeta {
    origin: VarOrigin,
    owner_func_depth: usize,
    captured: bool,
    // modified: bool,
    // no_writeback: bool,
    // has_writeback: bool,
    // declared: bool,
}

struct FuncState {
    func_ind: usize,
    // captures: Vec<ResolvedCapture>,
    // capture_vars: Vec<VarId>,
    // capture_map: HashMap<VarId, usize>,
    // param_vars: Vec<VarId>,
    // body_node_ind: usize,
    has_env: bool,
}

struct ResolveCtx {
    vars: HashMap<VarId, VarMeta>,
    func_stack: Vec<FuncState>,
    finished_funcs: Vec<FuncState>,
    next_func_ind: usize,
    // /// Mirrors `Lir::nodes` allocation order so `Local { node_ind, local_ind }`
    // /// matches `lower_hir_to_lir` 1-to-1.
    // next_node_ind: usize,
    // node_stack: Vec<usize>,
    // node_local_vars: HashMap<usize, Vec<Option<VarId>>>,

    next_label_id: usize,

    // node_parents: HashMap<usize, usize>,

    next_scope_id: usize,
    scope_stack: Vec<ScopeId>,
    scope_local_vars: HashMap<ScopeId, Vec<Option<VarId>>>,
}

impl ResolveCtx {
    fn new() -> Self {
        // let mut node_local_vars = HashMap::new();
        // node_local_vars.insert(0, Vec::new()); // Root node is always index 0

        let mut scope_local_vars = HashMap::new();
        scope_local_vars.insert(ScopeId(0), Vec::new());

        Self {
            vars: HashMap::new(),
            func_stack: Vec::new(),
            finished_funcs: Vec::new(),
            next_func_ind: 0,
            // next_node_ind: 1,
            // node_stack: vec![0],
            // node_local_vars,

            // next_label_id: 0,

            // node_parents: HashMap::new(),

            next_scope_id: 1,
            scope_stack: vec![ScopeId(0)],
            scope_local_vars,
            next_label_id: 0,

        }
    }

    // fn cur_node(&self) -> usize {
    //     *self.node_stack.last().unwrap()
    // }
    fn cur_scope(&self) -> ScopeId {
        *self.scope_stack.last().unwrap()
    }
    // fn push_scope(&mut self) -> usize {
    //     let parent = self.cur_node();

    //     let id = self.next_node_ind;
    //     self.next_node_ind += 1;
    //     self.node_stack.push(id);

    //     self.node_parents.insert(id, parent);

    //     self.node_local_vars.insert(id, Vec::new());
    //     id
    // }
    fn push_scope(&mut self) -> ScopeId {
        let id = ScopeId(self.next_scope_id);
        self.next_scope_id += 1;
        self.scope_stack.push(id);
        self.scope_local_vars.insert(id, Vec::new());
         id
    }
    // fn pop_scope(&mut self) {
    //     self.node_stack.pop();
    // }
    fn pop_scope(&mut self) {
        self.scope_stack.pop();
    }
    // fn alloc_temp_local(&mut self) {
    //     let node = self.cur_node();
    //     self.node_local_vars.entry(node).or_default().push(None);
    // }

    fn alloc_hir_local(&mut self, id: VarId,
        // no_writeback: bool, declared: bool
    ) {
        // let node = self.cur_node();
        // let slots = self.node_local_vars.entry(node).or_default();

        let scope = self.cur_scope();
        let slots = self.scope_local_vars.entry(scope).or_default();

        let local_ind = slots.len();

        slots.push(Some(id));

        let depth = self.func_stack.len();

        self.vars.insert(
            id,
            VarMeta {
                origin: VarOrigin::Local {
                    // node_ind: node,
                    node_ind: scope.0,
                    local_ind,
                },
                owner_func_depth: depth,
                captured: false,
                // modified: false,
                // no_writeback,
                // has_writeback: false,
                // declared,
            },
        );
    }

    fn predeclare_seq(&mut self, stmts: &[HirExpr<'_>]) {
        for stmt in stmts {
            match stmt {
                HirExpr::Func {
                    var_id: Some(id), ..
                } => {
                    if !self.vars.contains_key(id) {
                        self.alloc_hir_local(*id
                            // ,false, false
                        );
                    }
                }
                _ => {}
            }
        }
    }

    fn access_var(&mut self, id: VarId) { //-> VarStorage
        let meta = self.vars.get_mut(&id).expect("unresolved VarId in HIR");
        let owner_depth = meta.owner_func_depth;
        let cur_depth = self.func_stack.len();

        // let base_storage = match meta.origin {
        //     VarOrigin::Param {
        //         func_ind,
        //         param_ind,
        //     } => VarStorage::Param {
        //         func_ind,
        //         param_ind,
        //     },
        //     VarOrigin::Local {
        //         node_ind,
        //         local_ind,
        //     } => VarStorage::Local {
        //         node_ind,
        //         local_ind,
        //     },
        // };

        if owner_depth == cur_depth {
            // return base_storage;
            return; // Same function — not captured (unless another nested function captures it)
        }

        meta.captured = true;

        // Every enclosing function on the call stack between owner_depth and cur_depth
        // must forward the active Env pointer (`has_env = true`)
        for depth_idx in owner_depth..cur_depth {
            self.func_stack[depth_idx].has_env = true;
        }

        //
        // if !meta.declared {
        //     // Forward capture before declaration (e.g. mutual recursion)
        //     meta.modified = true;
        // }

        // let mut cur_storage = base_storage;
        // for depth_idx in owner_depth..cur_depth {
        //     let func_state = &mut self.func_stack[depth_idx];
        //     let cap_ind = if let Some(&existing) = func_state.capture_map.get(&id) {
        //         existing
        //     } else {
        //         let idx = func_state.captures.len();
        //         func_state.captures.push(ResolvedCapture {
        //             source: cur_storage,
        //             is_ref: false,
        //         });
        //         func_state.capture_vars.push(id);
        //         func_state.capture_map.insert(id, idx);
        //         idx
        //     };
        //     cur_storage = VarStorage::Capture {
        //         func_ind: func_state.func_ind,
        //         capture_ind: cap_ind,
        //     };
        // }
        // cur_storage
    }
}

pub fn resolve_hir(exprs: &[HirExpr<'_>]) -> HirResolution {
    let mut ctx = ResolveCtx::new();
    walk_seq(exprs, &mut ctx);

    // // 1. Apply writeback mutation rule
    // for meta in ctx.vars.values_mut() {
    //     if meta.has_writeback && !meta.no_writeback {
    //         meta.modified = true;
    //     }
    // }

    // // 2. Build ResolvedVar map
    // let mut resolved_vars = HashMap::with_capacity(ctx.vars.len());
    // for (&id, meta) in &ctx.vars {
    //     let storage = match meta.origin {
    //         VarOrigin::Param {
    //             func_ind,
    //             param_ind,
    //         } => VarStorage::Param {
    //             func_ind,
    //             param_ind,
    //         },
    //         VarOrigin::Local {
    //             node_ind,
    //             local_ind,
    //         } => VarStorage::Local {
    //             node_ind,
    //             local_ind,
    //         },
    //     };
    //     resolved_vars.insert(
    //         id,
    //         ResolvedVar {
    //             storage,
    //             is_ref: meta.captured && meta.modified,
    //         },
    //     );
    // }

    // // 3. Build ResolvedFunc table ordered by `func_ind`
    // ctx.finished_funcs.sort_by_key(|f| f.func_ind);
    // let mut funcs = Vec::with_capacity(ctx.finished_funcs.len());
    // for mut f in ctx.finished_funcs {
    //     for (i, cap) in f.captures.iter_mut().enumerate() {
    //         let root_var = f.capture_vars[i];
    //         cap.is_ref = resolved_vars[&root_var].is_ref;
    //     }
    //     let param_is_ref = f
    //         .param_vars
    //         .iter()
    //         .map(|pid| resolved_vars[pid].is_ref)
    //         .collect();
    //     funcs.push(ResolvedFunc {
    //         captures: f.captures,
    //         param_is_ref,
    //         capture_vars: f.capture_vars,
    //     });
    // }

    // // 4. Build per-node `MakeStackVarRef` mask
    // let mut node_local_refs = HashMap::with_capacity(ctx.node_local_vars.len());

    // for (node_ind, slots) in ctx.node_local_vars {
    //     let refs = slots.into_iter()
    //         .map(|opt_id| opt_id.is_some_and(|id| resolved_vars[&id].is_ref))
    //         .collect();
    //     node_local_refs.insert(node_ind, refs);
    // }

    // HirResolution {
    //     vars: resolved_vars,
    //     funcs,
    //     node_local_refs,

    //     next_label_id: ctx.next_label_id,
    // }

    //
    // 1. Group captured variables by their owning lexical node_ind
    // let mut node_captured_vars: HashMap<usize, Vec<VarId>> = HashMap::new();
    let mut node_captured_vars: HashMap<ScopeId, Vec<VarId>> = HashMap::new();

    for (&var_id, meta) in &ctx.vars {
        if meta.captured {
            let owner_scope  = match meta.origin {
                // VarOrigin::Local { node_ind, .. } => node_ind,
                // VarOrigin::Param { body_node_ind, .. } => body_node_ind,

                VarOrigin::Local { node_ind, .. } => ScopeId(node_ind),
                VarOrigin::Param { body_scope, .. } => body_scope,
            };
            // node_captured_vars.entry(owner_node).or_default().push(var_id);
            node_captured_vars.entry(owner_scope).or_default().push(var_id);
        }
    }

    // 2. Sort each node's captured VarIds for deterministic slot_ind assignment
    // let mut var_to_env_slot: HashMap<VarId, (usize, usize)> = HashMap::new();
    // let mut node_env_slots: HashMap<usize, usize> = HashMap::new();

    let mut var_to_env_slot: HashMap<VarId, (ScopeId, usize)> = HashMap::new();
    let mut node_env_slots: HashMap<ScopeId, usize> = HashMap::new();

    // for (owner_node, mut vars) in node_captured_vars
    for (owner_scope, mut vars) in node_captured_vars
    {
        vars.sort_by_key(|v| v.0);
        // node_env_slots.insert(owner_node, vars.len());

        node_env_slots.insert(owner_scope, vars.len());

        for (slot_ind, var_id) in vars.into_iter().enumerate() {
            // var_to_env_slot.insert(var_id, (owner_node, slot_ind));
            var_to_env_slot.insert(var_id, (owner_scope, slot_ind));
        }
    }

    // 3. Build final ResolvedVar map
    let mut resolved_vars = HashMap::with_capacity(ctx.vars.len());
    for (&id, meta) in &ctx.vars {
        let param_source = match meta.origin {
            VarOrigin::Param { func_ind, param_ind, .. } => Some((func_ind, param_ind)),
            VarOrigin::Local { .. } => None,
        };
        // let storage = if let Some(&(owner_node, slot_ind)) = var_to_env_slot.get(&id) {
        //     VarStorage::Env { owner_node, slot_ind }
        let storage = if let Some(&(owner_scope, slot_ind)) = var_to_env_slot.get(&id) {
            VarStorage::Env { owner_scope, slot_ind }
        } else {
            match meta.origin {
                VarOrigin::Param { func_ind, param_ind, .. } => {
                    VarStorage::Param { func_ind, param_ind }
                }
                VarOrigin::Local { node_ind, local_ind } => {
                    VarStorage::Local { node_ind, local_ind }
                }
            }
        };
        resolved_vars.insert(id, ResolvedVar { storage, param_source });
    }

    // 4. Finalize ResolvedFunc list
    ctx.finished_funcs.sort_by_key(|f| f.func_ind);
    let funcs = ctx.finished_funcs
        .into_iter()
        .map(|f| ResolvedFunc {
            has_env: f.has_env,
            // body_node_ind: f.body_node_ind,
        })
        .collect();

    HirResolution {
        vars: resolved_vars,
        funcs,
        node_env_slots,
        // node_parents: ctx.node_parents,
        next_label_id: ctx.next_label_id,
    }
}

fn walk_seq(stmts: &[HirExpr<'_>], ctx: &mut ResolveCtx) {
    ctx.predeclare_seq(stmts);

    // Track labels seen so far in this sequence to detect backward `Goto`s across `VarDecl`s.
    // let mut seen_labels: HashSet<LabelId> = HashSet::new();
    // let mut decl_history: Vec<(usize, VarId)> = Vec::new();
    // let mut label_positions: HashMap<LabelId, usize> = HashMap::new();

    for (_stmt_idx, expr) in stmts.iter().enumerate() {
        // match expr {
        //     HirExpr::Label(id, _, _) => {
        //         // ctx.next_label_id = ctx.next_label_id.max(id.0 + 1);

        //         seen_labels.insert(*id);
        //         label_positions.insert(*id, stmt_idx);
        //     }
        //     HirExpr::Goto(target, _) => {
        //         if seen_labels.contains(target) {
        //             let label_idx = label_positions[target];
        //             for &(decl_idx, var_id) in &decl_history {
        //                 if decl_idx > label_idx && decl_idx < stmt_idx {
        //                     if let Some(meta) = ctx.vars.get_mut(&var_id) {
        //                         meta.modified = false; //true;
        //                     }
        //                 }
        //             }
        //         }
        //     }
        //     HirExpr::VarDecl { id, .. } => {
        //         decl_history.push((stmt_idx, *id));
        //     }
        //     _ => {}
        // }
        walk_expr(expr, ctx);
    }
}

fn walk_step(step: &HirAccessStep<'_>, ctx: &mut ResolveCtx) {
    match step {
        HirAccessStep::FieldName(_, _) | HirAccessStep::FieldIndex(_, _) => {}
        HirAccessStep::Index(idx_expr, _) => walk_expr(idx_expr, ctx),
        HirAccessStep::Call(args, _) => {
            // Mirrors `lir.block_start` + `lir.decl_anon_var(self_var)`
            // ctx.push_scope();
            // ctx.alloc_temp_local();
            for arg in args.iter().rev() {
                walk_expr(arg, ctx);
            }
            // ctx.pop_scope();
        }
        HirAccessStep::CallField(_, args, _) => {
            // Mirrors outer `block_start` + `decl_anon_var(self_var)` + inner `block_start`
            // ctx.push_scope();
            // ctx.alloc_temp_local();
            // ctx.push_scope();
            for arg in args.iter().rev() {
                walk_expr(arg, ctx);
            }
            // ctx.pop_scope();
            // ctx.pop_scope();
        }
    }
}

fn walk_expr(expr: &HirExpr<'_>, ctx: &mut ResolveCtx) {
    match expr {
        HirExpr::Nil(_)
        | HirExpr::Void(_)
        | HirExpr::Bool(..)
        | HirExpr::Int(..)
        | HirExpr::Float(..)
        | HirExpr::String(..)
        | HirExpr::Include(..)
        | HirExpr::GlobalConst{..}
        | HirExpr::Break(..)
        | HirExpr::Continue(..)
        // | HirExpr::Label(..)
        | HirExpr::Goto(..) => {}
        HirExpr::LocalVar{id,..} => {
            ctx.access_var(*id);
        }
        HirExpr::Label(id, _, _) => {
            ctx.next_label_id = ctx.next_label_id.max(id.0 + 1);
        }
        HirExpr::VarDecl {
            id,
            init,
            // no_writeback,
            ..
        } => {
            if let Some(init_expr) = init {
                walk_expr(init_expr, ctx);
            }
            // if let Some(meta) = ctx.vars.get_mut(id) {
            //     // meta.declared = true;
            // } else
            if !ctx.vars.contains_key(id)
            {
                ctx.alloc_hir_local(*id
                    // , *no_writeback, true
                );
            }
        }
        HirExpr::SetLocal { id, rhs, .. } => {
            walk_expr(rhs, ctx);
            ctx.access_var(*id);
            // if let Some(meta) = ctx.vars.get_mut(id) {
            //     meta.modified = true;
            //     meta.no_writeback = false;
            // }
        }
        HirExpr::Unary { expr, .. }
            // | HirExpr::ToString(expr, _)
        => {
            walk_expr(expr, ctx);
        }
        HirExpr::ToString(expr, _) => {
            ctx.push_scope();                      // <-- matches 1st block_start
            walk_expr(expr, ctx);                 // <-- walks `expr` at the same `node_ind`
            ctx.push_scope();                      // <-- matches 2nd block_start
            ctx.pop_scope();                       // <-- matches 2nd block_end
            ctx.pop_scope();                       // <-- matches 1st block_end
        }
        HirExpr::Binary { lhs, rhs, .. } => {
            walk_expr(lhs, ctx);
            walk_expr(rhs, ctx);
        }
        HirExpr::ShortCircuit { terms, .. } => {
            // ctx.push_scope();
            for term in terms {
                walk_expr(term, ctx);
            }
            // ctx.pop_scope();
        }
        HirExpr::CallMethod { args, .. } => {
            for arg in args.iter().rev() {
                walk_expr(arg, ctx);
            }
        }
        HirExpr::CallVal { callee, args, .. } => {
            walk_expr(callee, ctx);
            // ctx.push_scope();
            // ctx.alloc_temp_local(); // self_var
            for arg in args.iter().rev() {
                walk_expr(arg, ctx);
            }
            // ctx.pop_scope();
        }
        HirExpr::Array(elems, _) => {
            // ctx.push_scope();
            // ctx.alloc_temp_local(); // d_var
            for elem in elems {
                walk_expr(elem, ctx);
            }
            // ctx.pop_scope();
        }
        HirExpr::Dict(entries, _) => {
            // ctx.push_scope();
            // ctx.alloc_temp_local(); // d_var
            for (key, val) in entries {
                walk_expr(val, ctx);
                walk_expr(key, ctx);
            }
            // ctx.pop_scope();
        }
        HirExpr::GetChain { base, chain } => {
            walk_expr(base, ctx);
            for step in chain {
                walk_step(step, ctx);
            }
        }
        HirExpr::SetChain {
            base, chain, rhs, ..
        } => {
            let Some((target_step, prefix_steps)) = chain.split_last() else {
                return;
            };
            let last_call_chain_ind = prefix_steps.iter().rposition(
                |s| matches!(s, HirAccessStep::Call(..) | HirAccessStep::CallField(..)),
            );
            let wb_start = last_call_chain_ind.map(|i| i + 1).unwrap_or(0);
            walk_expr(base, ctx);
            for step in &prefix_steps[..wb_start] {
                walk_step(step, ctx);
            }
            for step in &prefix_steps[wb_start..] {
                if let HirAccessStep::Index(idx_expr, _) = step {
                    walk_expr(idx_expr, ctx);
                }
            }
            if let HirAccessStep::Index(idx_expr, _) = target_step {
                walk_expr(idx_expr, ctx);
            }
            walk_expr(rhs, ctx);
            if last_call_chain_ind.is_none() {
                if let HirExpr::LocalVar{id:root_id,..} = base.as_ref() {
                    ctx.access_var(*root_id);
                    // if let Some(meta) = ctx.vars.get_mut(root_id) {
                    //     meta.has_writeback = true;
                    // }
                }
            }
        }
        HirExpr::Block(stmts, _) => {
            // ctx.push_scope();
            ctx.push_scope();
            walk_seq(stmts, ctx);
            // ctx.pop_scope();
            ctx.pop_scope();
        }
        HirExpr::IfChain {
            branches,
            else_body,
            ..
        } => {
            ctx.push_scope();
            for (cond, body) in branches {
                ctx.push_scope();
                walk_expr(cond, ctx);
                walk_seq(body, ctx);
                ctx.pop_scope();
            }
            if let Some(else_stmts) = else_body {
                walk_seq(else_stmts, ctx);
            }
            ctx.pop_scope();
        }
        HirExpr::Loop { body, step, .. } => {
            ctx.push_scope();
            // ctx.alloc_temp_local(); // r_val
            ctx.push_scope(); // "loop" block
            ctx.push_scope(); // "continue" block
            walk_seq(body, ctx);
            ctx.pop_scope();
            if let Some(step_stmts) = step {
                walk_seq(step_stmts, ctx);
            }
            ctx.pop_scope();
            ctx.pop_scope();
        }
        HirExpr::Return(val, _) => {
            if let Some(v) = val {
                walk_expr(v, ctx);
            }
        }
        HirExpr::Func {
            var_id,
            params,
            variadic,
            body,
            ..
        } => {
            // let body_node_ind = ctx.cur_node();

            let func_ind = ctx.next_func_ind;
            ctx.next_func_ind += 1;
            ctx.push_scope(); // LirNodeType::Function

            let body_scope  = ctx.push_scope();

            //
            // ctx.push_scope(); // inner Block(Some("func"))
            // let mut param_vars = Vec::new();

            let non_var_len = if *variadic && !params.is_empty() {
                params.len() - 1
            } else {
                params.len()
            };

            let depth = ctx.func_stack.len() + 1;
            for (param_ind, (pid, _)) in params[..non_var_len].iter().enumerate() {
                // param_vars.push(*pid);

                ctx.vars.insert(
                    *pid,
                    VarMeta {
                        origin: VarOrigin::Param {
                            func_ind,
                            param_ind,

                            // body_node_ind,
                            body_scope,
                        },
                        owner_func_depth: depth,
                        captured: false,
                        // modified: false,
                        // no_writeback: false,
                        // has_writeback: false,
                        // declared: true,
                    },
                );
            }

            //
            ctx.func_stack.push(FuncState {
                func_ind,
                // captures: Vec::new(),
                // capture_vars: Vec::new(),
                // capture_map: HashMap::new(),
                // param_vars,
                // body_node_ind,
                has_env: false,
            });

            //
            if *variadic {
                if let Some((vararg_pid, _)) = params.last() {
                    ctx.alloc_hir_local(*vararg_pid
                        // , false, true
                    );
                }
            }
            walk_seq(body, ctx);
            let finished = ctx.func_stack.pop().unwrap();
            ctx.finished_funcs.push(finished);
            ctx.pop_scope(); // inner "func" block
            ctx.pop_scope(); // Function node
            if let Some(id) = var_id {
                // if let Some(meta) = ctx.vars.get_mut(id) {
                //     // meta.declared = true;
                // } else

                if !ctx.vars.contains_key(id)
                {
                    ctx.alloc_hir_local(*id
                        // , false, true
                    );
                }
            }
        }
    }
}
