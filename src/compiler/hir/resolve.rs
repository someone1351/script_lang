use super::{HirAccessStep, HirExpr, LabelId, VarId};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarStorage {
    None,
    Local { node_ind: usize, local_ind: usize },
    Param { func_ind: usize, param_ind: usize },
    Capture { func_ind: usize, capture_ind: usize },
}

#[derive(Debug, Clone, Copy)]
pub struct ResolvedCapture {
    pub source: VarStorage,
    pub is_ref: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct ResolvedVar {
    pub storage: VarStorage,
    pub is_ref: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ResolvedFunc {
    pub captures: Vec<ResolvedCapture>,
    pub capture_vars: Vec<VarId>,
    pub param_is_ref: Vec<bool>,
}

#[derive(Debug, Clone, Default)]
pub struct HirResolution {
    pub vars: HashMap<VarId, ResolvedVar>,
    pub funcs: Vec<ResolvedFunc>,
    /// For each simulated `LirNode` (`node_ind`), whether each local slot (`local_ind`) needs `MakeStackVarRef`.
    pub node_local_refs: HashMap<usize, Vec<bool>>,

    pub next_label_id: usize,
}

#[derive(Debug, Clone, Copy)]
enum VarOrigin {
    Param { func_ind: usize, param_ind: usize },
    Local { node_ind: usize, local_ind: usize },
}

struct VarMeta {
    origin: VarOrigin,
    owner_func_depth: usize,
    captured: bool,
    modified: bool,
    no_writeback: bool,
    has_writeback: bool,
    declared: bool,
}

struct FuncState {
    func_ind: usize,
    captures: Vec<ResolvedCapture>,
    capture_vars: Vec<VarId>,
    capture_map: HashMap<VarId, usize>,
    param_vars: Vec<VarId>,
}

struct ResolveCtx {
    vars: HashMap<VarId, VarMeta>,
    func_stack: Vec<FuncState>,
    finished_funcs: Vec<FuncState>,
    next_func_ind: usize,
    /// Mirrors `Lir::nodes` allocation order so `Local { node_ind, local_ind }`
    /// matches `lower_hir_to_lir` 1-to-1.
    next_node_ind: usize,
    node_stack: Vec<usize>,
    node_local_vars: HashMap<usize, Vec<Option<VarId>>>,

    next_label_id: usize,
}

impl ResolveCtx {
    fn new() -> Self {
        let mut node_local_vars = HashMap::new();
        node_local_vars.insert(0, Vec::new()); // Root node is always index 0
        Self {
            vars: HashMap::new(),
            func_stack: Vec::new(),
            finished_funcs: Vec::new(),
            next_func_ind: 0,
            next_node_ind: 1,
            node_stack: vec![0],
            node_local_vars,

            next_label_id: 0,
        }
    }

    fn cur_node(&self) -> usize {
        *self.node_stack.last().unwrap()
    }

    fn push_node(&mut self) -> usize {
        let id = self.next_node_ind;
        self.next_node_ind += 1;
        self.node_stack.push(id);
        self.node_local_vars.insert(id, Vec::new());
        id
    }

    fn pop_node(&mut self) {
        self.node_stack.pop();
    }

    fn alloc_temp_local(&mut self) {
        let node = self.cur_node();
        self.node_local_vars.entry(node).or_default().push(None);
    }

    fn alloc_hir_local(&mut self, id: VarId, no_writeback: bool, declared: bool) {
        let node = self.cur_node();
        let slots = self.node_local_vars.entry(node).or_default();
        let local_ind = slots.len();
        slots.push(Some(id));

        let depth = self.func_stack.len();
        self.vars.insert(
            id,
            VarMeta {
                origin: VarOrigin::Local {
                    node_ind: node,
                    local_ind,
                },
                owner_func_depth: depth,
                captured: false,
                modified: false,
                no_writeback,
                has_writeback: false,
                declared,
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
                        self.alloc_hir_local(*id, false, false);
                    }
                }
                _ => {}
            }
        }
    }

    fn access_var(&mut self, id: VarId) -> VarStorage {
        let meta = self.vars.get_mut(&id).expect("unresolved VarId in HIR");
        let owner_depth = meta.owner_func_depth;
        let cur_depth = self.func_stack.len();

        let base_storage = match meta.origin {
            VarOrigin::Param {
                func_ind,
                param_ind,
            } => VarStorage::Param {
                func_ind,
                param_ind,
            },
            VarOrigin::Local {
                node_ind,
                local_ind,
            } => VarStorage::Local {
                node_ind,
                local_ind,
            },
        };

        if owner_depth == cur_depth {
            return base_storage;
        }

        meta.captured = true;
        if !meta.declared {
            // Forward capture before declaration (e.g. mutual recursion)
            meta.modified = true;
        }

        let mut cur_storage = base_storage;
        for depth_idx in owner_depth..cur_depth {
            let func_state = &mut self.func_stack[depth_idx];
            let cap_ind = if let Some(&existing) = func_state.capture_map.get(&id) {
                existing
            } else {
                let idx = func_state.captures.len();
                func_state.captures.push(ResolvedCapture {
                    source: cur_storage,
                    is_ref: false,
                });
                func_state.capture_vars.push(id);
                func_state.capture_map.insert(id, idx);
                idx
            };
            cur_storage = VarStorage::Capture {
                func_ind: func_state.func_ind,
                capture_ind: cap_ind,
            };
        }
        cur_storage
    }
}

pub fn resolve_hir(exprs: &[HirExpr<'_>]) -> HirResolution {
    let mut ctx = ResolveCtx::new();
    walk_seq(exprs, &mut ctx);

    // 1. Apply writeback mutation rule
    for meta in ctx.vars.values_mut() {
        if meta.has_writeback && !meta.no_writeback {
            meta.modified = true;
        }
    }

    // 2. Build ResolvedVar map
    let mut resolved_vars = HashMap::with_capacity(ctx.vars.len());
    for (&id, meta) in &ctx.vars {
        let storage = match meta.origin {
            VarOrigin::Param {
                func_ind,
                param_ind,
            } => VarStorage::Param {
                func_ind,
                param_ind,
            },
            VarOrigin::Local {
                node_ind,
                local_ind,
            } => VarStorage::Local {
                node_ind,
                local_ind,
            },
        };
        resolved_vars.insert(
            id,
            ResolvedVar {
                storage,
                is_ref: meta.captured && meta.modified,
            },
        );
    }

    // 3. Build ResolvedFunc table ordered by `func_ind`
    ctx.finished_funcs.sort_by_key(|f| f.func_ind);
    let mut funcs = Vec::with_capacity(ctx.finished_funcs.len());
    for mut f in ctx.finished_funcs {
        for (i, cap) in f.captures.iter_mut().enumerate() {
            let root_var = f.capture_vars[i];
            cap.is_ref = resolved_vars[&root_var].is_ref;
        }
        let param_is_ref = f
            .param_vars
            .iter()
            .map(|pid| resolved_vars[pid].is_ref)
            .collect();
        funcs.push(ResolvedFunc {
            captures: f.captures,
            param_is_ref,
            capture_vars: f.capture_vars,
        });
    }

    // 4. Build per-node `MakeStackVarRef` mask
    let mut node_local_refs = HashMap::with_capacity(ctx.node_local_vars.len());

    for (node_ind, slots) in ctx.node_local_vars {
        let refs = slots.into_iter()
            .map(|opt_id| opt_id.is_some_and(|id| resolved_vars[&id].is_ref))
            .collect();
        node_local_refs.insert(node_ind, refs);
    }

    HirResolution {
        vars: resolved_vars,
        funcs,
        node_local_refs,

        next_label_id: ctx.next_label_id,
    }
}

fn walk_seq(stmts: &[HirExpr<'_>], ctx: &mut ResolveCtx) {
    ctx.predeclare_seq(stmts);

    // Track labels seen so far in this sequence to detect backward `Goto`s across `VarDecl`s.
    let mut seen_labels: HashSet<LabelId> = HashSet::new();
    let mut decl_history: Vec<(usize, VarId)> = Vec::new();
    let mut label_positions: HashMap<LabelId, usize> = HashMap::new();

    for (stmt_idx, expr) in stmts.iter().enumerate() {
        match expr {
            HirExpr::Label(id, _, _) => {
                // ctx.next_label_id = ctx.next_label_id.max(id.0 + 1);

                seen_labels.insert(*id);
                label_positions.insert(*id, stmt_idx);
            }
            HirExpr::Goto(target, _) => {
                if seen_labels.contains(target) {
                    let label_idx = label_positions[target];
                    for &(decl_idx, var_id) in &decl_history {
                        if decl_idx > label_idx && decl_idx < stmt_idx {
                            if let Some(meta) = ctx.vars.get_mut(&var_id) {
                                meta.modified = false; //true;
                            }
                        }
                    }
                }
            }
            HirExpr::VarDecl { id, .. } => {
                decl_history.push((stmt_idx, *id));
            }
            _ => {}
        }
        walk_expr(expr, ctx);
    }
}

fn walk_step(step: &HirAccessStep<'_>, ctx: &mut ResolveCtx) {
    match step {
        HirAccessStep::FieldName(_, _) | HirAccessStep::FieldIndex(_, _) => {}
        HirAccessStep::Index(idx_expr, _) => walk_expr(idx_expr, ctx),
        HirAccessStep::Call(args, _) => {
            // Mirrors `lir.block_start` + `lir.decl_anon_var(self_var)`
            ctx.push_node();
            ctx.alloc_temp_local();
            for arg in args.iter().rev() {
                walk_expr(arg, ctx);
            }
            ctx.pop_node();
        }
        HirAccessStep::CallField(_, args, _) => {
            // Mirrors outer `block_start` + `decl_anon_var(self_var)` + inner `block_start`
            ctx.push_node();
            ctx.alloc_temp_local();
            ctx.push_node();
            for arg in args.iter().rev() {
                walk_expr(arg, ctx);
            }
            ctx.pop_node();
            ctx.pop_node();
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
            no_writeback,
            ..
        } => {
            if let Some(init_expr) = init {
                walk_expr(init_expr, ctx);
            }
            if let Some(meta) = ctx.vars.get_mut(id) {
                meta.declared = true;
            } else {
                ctx.alloc_hir_local(*id, *no_writeback, true);
            }
        }
        HirExpr::SetLocal { id, rhs, .. } => {
            walk_expr(rhs, ctx);
            ctx.access_var(*id);
            if let Some(meta) = ctx.vars.get_mut(id) {
                meta.modified = true;
                meta.no_writeback = false;
            }
        }
        HirExpr::Unary { expr, .. }
            // | HirExpr::ToString(expr, _)
        => {
            walk_expr(expr, ctx);
        }
        HirExpr::ToString(expr, _) => {
            ctx.push_node();                      // <-- matches 1st block_start
            walk_expr(expr, ctx);                 // <-- walks `expr` at the same `node_ind`
            ctx.push_node();                      // <-- matches 2nd block_start
            ctx.pop_node();                       // <-- matches 2nd block_end
            ctx.pop_node();                       // <-- matches 1st block_end
        }
        HirExpr::Binary { lhs, rhs, .. } => {
            walk_expr(lhs, ctx);
            walk_expr(rhs, ctx);
        }
        HirExpr::ShortCircuit { terms, .. } => {
            ctx.push_node();
            for term in terms {
                walk_expr(term, ctx);
            }
            ctx.pop_node();
        }
        HirExpr::CallMethod { args, .. } => {
            for arg in args.iter().rev() {
                walk_expr(arg, ctx);
            }
        }
        HirExpr::CallVal { callee, args, .. } => {
            walk_expr(callee, ctx);
            ctx.push_node();
            ctx.alloc_temp_local(); // self_var
            for arg in args.iter().rev() {
                walk_expr(arg, ctx);
            }
            ctx.pop_node();
        }
        HirExpr::Array(elems, _) => {
            ctx.push_node();
            ctx.alloc_temp_local(); // d_var
            for elem in elems {
                walk_expr(elem, ctx);
            }
            ctx.pop_node();
        }
        HirExpr::Dict(entries, _) => {
            ctx.push_node();
            ctx.alloc_temp_local(); // d_var
            for (key, val) in entries {
                walk_expr(val, ctx);
                walk_expr(key, ctx);
            }
            ctx.pop_node();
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
                    if let Some(meta) = ctx.vars.get_mut(root_id) {
                        meta.has_writeback = true;
                    }
                }
            }
        }
        HirExpr::Block(stmts, _) => {
            ctx.push_node();
            walk_seq(stmts, ctx);
            ctx.pop_node();
        }
        HirExpr::IfChain {
            branches,
            else_body,
            ..
        } => {
            ctx.push_node();
            for (cond, body) in branches {
                ctx.push_node();
                walk_expr(cond, ctx);
                walk_seq(body, ctx);
                ctx.pop_node();
            }
            if let Some(else_stmts) = else_body {
                walk_seq(else_stmts, ctx);
            }
            ctx.pop_node();
        }
        HirExpr::Loop { body, step, .. } => {
            ctx.push_node();
            ctx.alloc_temp_local(); // r_val
            ctx.push_node(); // "loop" block
            ctx.push_node(); // "continue" block
            walk_seq(body, ctx);
            ctx.pop_node();
            if let Some(step_stmts) = step {
                walk_seq(step_stmts, ctx);
            }
            ctx.pop_node();
            ctx.pop_node();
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
            ctx.push_node(); // LirNodeType::Function
            ctx.push_node(); // inner Block(Some("func"))
            let mut param_vars = Vec::new();
            let non_var_len = if *variadic && !params.is_empty() {
                params.len() - 1
            } else {
                params.len()
            };
            let depth = ctx.func_stack.len() + 1;
            for (param_ind, (pid, _)) in params[..non_var_len].iter().enumerate() {
                param_vars.push(*pid);
                ctx.vars.insert(
                    *pid,
                    VarMeta {
                        origin: VarOrigin::Param {
                            func_ind,
                            param_ind,
                        },
                        owner_func_depth: depth,
                        captured: false,
                        modified: false,
                        no_writeback: false,
                        has_writeback: false,
                        declared: true,
                    },
                );
            }
            ctx.func_stack.push(FuncState {
                func_ind,
                captures: Vec::new(),
                capture_vars: Vec::new(),
                capture_map: HashMap::new(),
                param_vars,
            });
            if *variadic {
                if let Some((vararg_pid, _)) = params.last() {
                    ctx.alloc_hir_local(*vararg_pid, false, true);
                }
            }
            walk_seq(body, ctx);
            let finished = ctx.func_stack.pop().unwrap();
            ctx.finished_funcs.push(finished);
            ctx.pop_node(); // inner "func" block
            ctx.pop_node(); // Function node
            if let Some(id) = var_id {
                if let Some(meta) = ctx.vars.get_mut(id) {
                    meta.declared = true;
                } else {
                    ctx.alloc_hir_local(*id, false, true);
                }
            }
        }
    }
}
