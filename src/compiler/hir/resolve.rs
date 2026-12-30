use super::{HirAccessStep, HirExpr, VarId};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScopeId(pub usize);


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarStorage {
    None,
    Local { node_ind: usize, local_ind: usize },
    Param { func_ind: usize, param_ind: usize },

    // Variable lives in an Env allocated at `owner_node` at `slot_ind`.
    // (When accessed from `cur_node`, `upvalues_depth` is computed via `HirResolution::upvalues_depth`)
    Env { owner_scope: ScopeId, slot_ind: usize },
}

#[derive(Debug, Clone, Copy)]
pub struct ResolvedVar {
    pub storage: VarStorage,

    // If a captured Param is copied into its function's Env at entry, keep its param_ind
    pub param_source: Option<(usize, usize)>,
}

#[derive(Debug, Clone, Default)]
pub struct ResolvedFunc {
    // True if this function accesses ANY variable from an outer Env (i.e., needs an incoming Env slot)
    pub has_env: bool,
}

#[derive(Debug, Clone, Default)]
pub struct HirResolution {
    pub vars: HashMap<VarId, ResolvedVar>,
    pub funcs: Vec<ResolvedFunc>,
    pub next_label_id: usize,
    pub node_env_slots: HashMap<ScopeId, usize>,
}

#[derive(Debug, Clone, Copy)]
enum VarOrigin {
    Param {
        func_ind: usize, param_ind: usize,
        body_scope: ScopeId,
    },
    Local { node_ind: usize, local_ind: usize },
}

struct VarMeta {
    origin: VarOrigin,
    owner_func_depth: usize,
    captured: bool,
}

struct FuncState {
    func_ind: usize,
    has_env: bool,
}

struct ResolveCtx {
    vars: HashMap<VarId, VarMeta>,
    func_stack: Vec<FuncState>,
    finished_funcs: Vec<FuncState>,
    next_func_ind: usize,
    next_label_id: usize,
    next_scope_id: usize,
    scope_stack: Vec<ScopeId>,
    scope_local_vars: HashMap<ScopeId, Vec<Option<VarId>>>,
}

impl ResolveCtx {
    fn new() -> Self {
        let mut scope_local_vars = HashMap::new();
        scope_local_vars.insert(ScopeId(0), Vec::new());

        Self {
            vars: HashMap::new(),
            func_stack: Vec::new(),
            finished_funcs: Vec::new(),
            next_func_ind: 0,
            next_scope_id: 1,
            scope_stack: vec![ScopeId(0)],
            scope_local_vars,
            next_label_id: 0,
        }
    }

    fn cur_scope(&self) -> ScopeId {
        *self.scope_stack.last().unwrap()
    }

    fn push_scope(&mut self) -> ScopeId {
        let id = ScopeId(self.next_scope_id);
        self.next_scope_id += 1;
        self.scope_stack.push(id);
        self.scope_local_vars.insert(id, Vec::new());
         id
    }

    fn pop_scope(&mut self) {
        self.scope_stack.pop();
    }

    fn alloc_hir_local(&mut self, id: VarId) {
        let scope = self.cur_scope();
        let slots = self.scope_local_vars.entry(scope).or_default();
        let local_ind = slots.len();
        let depth = self.func_stack.len();

        slots.push(Some(id));

        self.vars.insert(
            id,
            VarMeta {
                origin: VarOrigin::Local { node_ind: scope.0, local_ind, },
                owner_func_depth: depth,
                captured: false,
            },
        );
    }

    fn predeclare_seq(&mut self, stmts: &[HirExpr<'_>]) {
        for stmt in stmts {
            match stmt {
                HirExpr::Func { var_id: Some(id), .. } => {
                    if !self.vars.contains_key(id) {
                        self.alloc_hir_local(*id);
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

        if owner_depth == cur_depth {
            return; // Same function — not captured (unless another nested function captures it)
        }

        meta.captured = true;

        // Every enclosing function on the call stack between owner_depth and cur_depth
        // must forward the active Env pointer (`has_env = true`)
        for depth_idx in owner_depth..cur_depth {
            self.func_stack[depth_idx].has_env = true;
        }
    }
}

pub fn resolve_hir(exprs: &[HirExpr<'_>]) -> HirResolution {
    let mut ctx = ResolveCtx::new();
    walk_seq(exprs, &mut ctx);

    // 1. Group captured variables by their owning lexical node_ind
    // let mut node_captured_vars: HashMap<usize, Vec<VarId>> = HashMap::new();
    let mut node_captured_vars: HashMap<ScopeId, Vec<VarId>> = HashMap::new();

    for (&var_id, meta) in &ctx.vars {
        if meta.captured {
            let owner_scope  = match meta.origin {
                VarOrigin::Local { node_ind, .. } => ScopeId(node_ind),
                VarOrigin::Param { body_scope, .. } => body_scope,
            };

            node_captured_vars.entry(owner_scope).or_default().push(var_id);
        }
    }

    // 2. Sort each node's captured VarIds for deterministic slot_ind assignment
    let mut var_to_env_slot: HashMap<VarId, (ScopeId, usize)> = HashMap::new();
    let mut node_env_slots: HashMap<ScopeId, usize> = HashMap::new();

    for (owner_scope, mut vars) in node_captured_vars {
        vars.sort_by_key(|v| v.0);
        node_env_slots.insert(owner_scope, vars.len());

        for (slot_ind, var_id) in vars.into_iter().enumerate() {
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

    let funcs = ctx.finished_funcs.into_iter()
        .map(|f| ResolvedFunc {has_env: f.has_env,})
        .collect();

    HirResolution {
        vars: resolved_vars,
        funcs,
        node_env_slots,
        next_label_id: ctx.next_label_id,
    }
}

fn walk_seq(stmts: &[HirExpr<'_>], ctx: &mut ResolveCtx) {
    ctx.predeclare_seq(stmts);

    // Track labels seen so far in this sequence to detect backward `Goto`s across `VarDecl`s.

    for expr in stmts.iter() {
        walk_expr(expr, ctx);
    }
}

fn walk_step(step: &HirAccessStep<'_>, ctx: &mut ResolveCtx) {
    match step {
        HirAccessStep::FieldName(_, _) | HirAccessStep::FieldIndex(_, _) => {}
        HirAccessStep::Index(idx_expr, _) => walk_expr(idx_expr, ctx),
        HirAccessStep::Call(args, _) => {
            for arg in args.iter().rev() {
                walk_expr(arg, ctx);
            }
        }
        HirAccessStep::CallField(_, args, _) => {
            for arg in args.iter().rev() {
                walk_expr(arg, ctx);
            }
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
        | HirExpr::Goto{..}
        => { }
        HirExpr::LocalVar{id,..} => {
            ctx.access_var(*id);
        }
        HirExpr::Label{label_id:id, ..} => {
            ctx.next_label_id = ctx.next_label_id.max(id.0 + 1);
        }
        HirExpr::VarDecl {id,init,..} => {
            if let Some(init_expr) = init {
                walk_expr(init_expr, ctx);
            }

            if !ctx.vars.contains_key(id) {
                ctx.alloc_hir_local(*id);
            }
        }
        HirExpr::SetLocal { id, rhs, .. } => {
            walk_expr(rhs, ctx);
            ctx.access_var(*id);
        }
        HirExpr::Unary { expr, .. } => {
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
            for term in terms {
                walk_expr(term, ctx);
            }
        }
        HirExpr::CallMethod { args, .. } => {
            for arg in args.iter().rev() {
                walk_expr(arg, ctx);
            }
        }
        HirExpr::CallVal { callee, args, .. } => {
            walk_expr(callee, ctx);

            for arg in args.iter().rev() {
                walk_expr(arg, ctx);
            }
        }
        HirExpr::Array(elems, _) => {
            for elem in elems {
                walk_expr(elem, ctx);
            }
        }
        HirExpr::Dict(entries, _) => {
            for (key, val) in entries {
                walk_expr(val, ctx);
                walk_expr(key, ctx);
            }
        }
        HirExpr::GetChain { base, chain } => {
            walk_expr(base, ctx);

            for step in chain {
                walk_step(step, ctx);
            }
        }
        HirExpr::SetChain {base, chain, rhs, ..} => {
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
                }
            }
        }
        HirExpr::Block(stmts, _) => {
            ctx.push_scope();
            walk_seq(stmts, ctx);
            ctx.pop_scope();
        }
        HirExpr::IfChain {branches,else_body,..} => {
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
            let func_ind = ctx.next_func_ind;

            ctx.next_func_ind += 1;
            ctx.push_scope();

            let body_scope  = ctx.push_scope();

            let non_var_len = if *variadic && !params.is_empty() {
                params.len() - 1
            } else {
                params.len()
            };

            let depth = ctx.func_stack.len() + 1;
            for (param_ind, (pid, _)) in params[..non_var_len].iter().enumerate() {
                ctx.vars.insert(
                    *pid,
                    VarMeta {
                        origin: VarOrigin::Param {func_ind,param_ind,body_scope,},
                        owner_func_depth: depth,
                        captured: false,
                    },
                );
            }

            //
            ctx.func_stack.push(FuncState { func_ind, has_env: false, });

            //
            if *variadic {
                if let Some((vararg_pid, _)) = params.last() {
                    ctx.alloc_hir_local(*vararg_pid);
                }
            }

            walk_seq(body, ctx);

            let finished = ctx.func_stack.pop().unwrap();
            ctx.finished_funcs.push(finished);
            ctx.pop_scope(); // inner "func" block
            ctx.pop_scope(); // Function node

            if let Some(id) = var_id {
                if !ctx.vars.contains_key(id) {
                    ctx.alloc_hir_local(*id);
                }
            }
        }
    }
}
