use super::{HirAccessStep, HirExpr, VarId};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CompId {
    pub scope: ScopeId,
    pub comp_ind: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash,PartialOrd, Ord)]
pub struct ScopeId(pub usize);


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarStorage {
    None,
    Local { node_ind: usize, local_ind: usize },
    Param { func_ind: usize, param_ind: usize },

    // Variable lives in an Env allocated at `owner_node` at `slot_ind`.
    // (When accessed from `cur_node`, `upvalues_depth` is computed via `HirResolution::upvalues_depth`)

    Env { owner_scope: ScopeId, comp_ind: usize, slot_ind: usize },
}

#[derive(Debug, Clone, Copy)]
pub struct ResolvedVar {
    pub storage: VarStorage,

    // If a captured Param is copied into its function's Env at entry, keep its param_ind
    pub param_source: Option<(usize, usize)>,
}

#[derive(Debug, Clone, Default)]
pub struct ResolvedFunc {
    /// Source `env_ind`s in the enclosing frame's active `Env` stack
    /// needed to populate `Closure.envs` at `ResultFunc`.
    pub capture_env_inds: Vec<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct HirResolution {
    pub vars: HashMap<VarId, ResolvedVar>,
    pub funcs: Vec<ResolvedFunc>,
    pub next_label_id: usize,

    /// For each `ScopeId`, ordered list of component slot counts (`comp_ind -> slots_num`).
    pub scope_env_comps: HashMap<ScopeId, Vec<usize>>,
    /// Maps `(accessing_scope, owner_scope, comp_ind)` -> flat `env_ind` in that frame's `state.envs`.
    pub env_indices: HashMap<(ScopeId, ScopeId, usize), usize>,
}

#[derive(Debug, Clone, Copy)]
enum VarOrigin {
    Param {
        func_ind: usize, param_ind: usize,
        body_scope: ScopeId,
    },
    Local { node_ind: usize,  },
}

struct VarMeta {
    origin: VarOrigin,
    owner_func_depth: usize,
    captured: bool,
}

struct FuncState {
    func_ind: usize,
    enclosing_scope: ScopeId,
    body_scope: ScopeId,
    parent_func: Option<usize>,
    direct_captures: HashSet<VarId>,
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
    scope_parent: HashMap<ScopeId, ScopeId>,
    scope_func: HashMap<ScopeId, Option<usize>>,
}

impl ResolveCtx {
    fn new() -> Self {
        let mut scope_local_vars = HashMap::new();
        scope_local_vars.insert(ScopeId(0), Vec::new());

        let mut scope_func = HashMap::new();
        scope_func.insert(ScopeId(0), None);

        Self {
            vars: HashMap::new(),
            func_stack: Vec::new(),
            finished_funcs: Vec::new(),
            next_func_ind: 0,
            next_label_id: 0,
            next_scope_id: 1,
            scope_stack: vec![ScopeId(0)],
            scope_local_vars,
            scope_parent: HashMap::new(),
            scope_func,
        }
    }
    fn cur_func(&self) -> Option<usize> {
        self.func_stack.last().map(|f| f.func_ind)
    }

    fn cur_scope(&self) -> ScopeId {
        *self.scope_stack.last().unwrap()
    }

    fn push_scope(&mut self) -> ScopeId {
        let parent = self.cur_scope();
        let id = ScopeId(self.next_scope_id);
        self.next_scope_id += 1;
        self.scope_stack.push(id);
        self.scope_local_vars.insert(id, Vec::new());

        self.scope_parent.insert(id, parent);
        self.scope_func.insert(id, self.cur_func());

        id
    }

    fn pop_scope(&mut self) {
        self.scope_stack.pop();
    }

    fn alloc_hir_local(&mut self, id: VarId) {
        let scope = self.cur_scope();
        let slots = self.scope_local_vars.entry(scope).or_default();
        // let local_ind = slots.len();
        let depth = self.func_stack.len();

        slots.push(Some(id));

        self.vars.insert(
            id,
            VarMeta {
                origin: VarOrigin::Local { node_ind: scope.0,  }, //local_ind,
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

        // // Every enclosing function on the call stack between owner_depth and cur_depth
        // // must forward the active Env pointer (`has_env = true`)
        // for depth_idx in owner_depth..cur_depth {
        //     self.func_stack[depth_idx].has_env = true;
        // }

        self.func_stack
            .last_mut()
            .expect("captured variable outside function")
            .direct_captures
            .insert(id);
    }
}

pub fn resolve_hir(exprs: &[HirExpr<'_>]) -> HirResolution {
    let mut ctx = ResolveCtx::new();
    walk_seq(exprs, &mut ctx);

    // 1. Group captured variables by their owning ScopeId.
    let mut node_captured_vars: HashMap<ScopeId, Vec<VarId>> = HashMap::new();
    let mut var_owner_scope: HashMap<VarId, ScopeId> = HashMap::new();

    for (&var_id, meta) in &ctx.vars {
        if meta.captured {
            let owner_scope  = match meta.origin {
                VarOrigin::Local { node_ind, .. } => ScopeId(node_ind),
                VarOrigin::Param { body_scope, .. } => body_scope,
            };

            node_captured_vars.entry(owner_scope).or_default().push(var_id);
            var_owner_scope.insert(var_id, owner_scope);
        }
    }

    // 2. Build co-capture graph per ScopeId and partition into connected components.
    let mut scope_adj: HashMap<ScopeId, HashMap<VarId, Vec<VarId>>> = HashMap::new();
    for func in &ctx.finished_funcs {
        let mut by_scope: HashMap<ScopeId, Vec<VarId>> = HashMap::new();
        for &vid in &func.direct_captures {
            if let Some(&owner_scope) = var_owner_scope.get(&vid) {
                by_scope.entry(owner_scope).or_default().push(vid);
            }
        }
        for (owner_scope, vids) in by_scope {
            let adj = scope_adj.entry(owner_scope).or_default();
            for i in 0..vids.len() {
                for j in (i + 1)..vids.len() {
                    adj.entry(vids[i]).or_default().push(vids[j]);
                    adj.entry(vids[j]).or_default().push(vids[i]);
                }
            }
        }
    }



    // 2. Sort each node's captured VarIds for deterministic slot_ind assignment
    let mut var_to_env_slot: HashMap<VarId, (ScopeId, usize, usize)> = HashMap::new();
    let mut scope_env_comps: HashMap<ScopeId, Vec<usize>> = HashMap::new();

    for (owner_scope, mut vars) in node_captured_vars {
        vars.sort_by_key(|v| v.0);
        // node_env_slots.insert(owner_scope, vars.len());

        // for (slot_ind, var_id) in vars.into_iter().enumerate() {
        //     var_to_env_slot.insert(var_id, (owner_scope, slot_ind));
        // }

        let adj = scope_adj.get(&owner_scope);
        let mut visited: HashSet<VarId> = HashSet::with_capacity(vars.len());
        let mut comp_slot_counts = Vec::new();

        for &start_var in &vars {
            if !visited.insert(start_var) {
                continue;
            }

            let mut comp_vars = vec![start_var];
            let mut queue = VecDeque::from([start_var]);
            while let Some(u) = queue.pop_front() {
                if let Some(neighbors) = adj.and_then(|m| m.get(&u)) {
                    for &v in neighbors {
                        if visited.insert(v) {
                            comp_vars.push(v);
                            queue.push_back(v);
                        }
                    }
                }
            }
            comp_vars.sort_by_key(|v| v.0);
            let comp_ind = comp_slot_counts.len();
            comp_slot_counts.push(comp_vars.len());
            for (slot_ind, var_id) in comp_vars.into_iter().enumerate() {
                var_to_env_slot.insert(var_id, (owner_scope, comp_ind, slot_ind));
            }
        }

        scope_env_comps.insert(owner_scope, comp_slot_counts);
    }

    //
    let mut dense_local_ind: HashMap<VarId, usize> = HashMap::new();
    for slots in ctx.scope_local_vars.values() {
        let mut next_local = 0;
        for vid in slots.iter().flatten() {
            if !var_to_env_slot.contains_key(vid) {
                dense_local_ind.insert(*vid, next_local);
                next_local += 1;
            }
        }
    }

    // 3. Build final ResolvedVar map
    let mut resolved_vars = HashMap::with_capacity(ctx.vars.len());

    for (&id, meta) in &ctx.vars {
        let param_source = match meta.origin {
            VarOrigin::Param { func_ind, param_ind, .. } => Some((func_ind, param_ind)),
            VarOrigin::Local { .. } => None,
        };

        // let storage = if let Some(&(owner_scope, slot_ind)) = var_to_env_slot.get(&id) {
        //     VarStorage::Env { owner_scope, slot_ind }
        let storage = if let Some(&(owner_scope, comp_ind, slot_ind)) = var_to_env_slot.get(&id) {
            VarStorage::Env { owner_scope, comp_ind, slot_ind }
        } else {
            match meta.origin {
                VarOrigin::Param { func_ind, param_ind, .. } => {
                    VarStorage::Param { func_ind, param_ind }
                }
                // VarOrigin::Local { node_ind, local_ind } => {
                //     VarStorage::Local { node_ind, local_ind }
                // }
                VarOrigin::Local { node_ind, .. } => {
                    VarStorage::Local { node_ind, local_ind: dense_local_ind[&id] }
                }
            }
        };

        resolved_vars.insert(id, ResolvedVar { storage, param_source });
    }

    // 4. Finalize ResolvedFunc list
    // 3. Compute transitive captured components per function (bottom-up).
    ctx.finished_funcs.sort_by_key(|f| f.func_ind);

    // let funcs = ctx.finished_funcs.into_iter()
    //     .map(|f| ResolvedFunc {has_env: f.has_env,})
    //     .collect();

    let num_funcs = ctx.finished_funcs.len();
    let mut func_comp_sets: Vec<HashSet<CompId>> = vec![HashSet::new(); num_funcs];
    for func in &ctx.finished_funcs {
        let set = &mut func_comp_sets[func.func_ind];
        for &vid in &func.direct_captures {
            let &(scope, comp_ind, _) = &var_to_env_slot[&vid];
            set.insert(CompId { scope, comp_ind });
        }
    }
    for func_ind in (0..num_funcs).rev() {
        if let Some(parent_func_ind) = ctx.finished_funcs[func_ind].parent_func {
            let child_comps: Vec<CompId> = func_comp_sets[func_ind].iter().copied().collect();
            for comp in child_comps {
                if ctx.scope_func[&comp.scope] != Some(parent_func_ind) {
                    func_comp_sets[parent_func_ind].insert(comp);
                }
            }
        }
    }
    let mut func_ordered_comps: Vec<Vec<CompId>> = Vec::with_capacity(num_funcs);
    let mut body_scope_to_func: HashMap<ScopeId, usize> = HashMap::with_capacity(num_funcs);
    for (func_ind, func) in ctx.finished_funcs.iter().enumerate() {
        let mut comps: Vec<CompId> = func_comp_sets[func_ind].iter().copied().collect();
        comps.sort();
        func_ordered_comps.push(comps);
        body_scope_to_func.insert(func.body_scope, func_ind);
    }
    let mut scope_active_envs: HashMap<ScopeId, Vec<CompId>> =
        HashMap::with_capacity(ctx.next_scope_id);
    let mut env_indices: HashMap<(ScopeId, ScopeId, usize), usize> = HashMap::new();
    for raw_id in 0..ctx.next_scope_id {
        let scope = ScopeId(raw_id);
        let mut active = if raw_id == 0 {
            Vec::new()
        } else if let Some(&func_ind) = body_scope_to_func.get(&scope) {
            func_ordered_comps[func_ind].clone()
        } else {
            let parent = ctx.scope_parent[&scope];
            scope_active_envs[&parent].clone()
        };
        if let Some(comps) = scope_env_comps.get(&scope) {
            for comp_ind in 0..comps.len() {
                active.push(CompId { scope, comp_ind });
            }
        }
        for (env_ind, &comp) in active.iter().enumerate() {
            env_indices.insert((scope, comp.scope, comp.comp_ind), env_ind);
        }
        scope_active_envs.insert(scope, active);
    }
    let funcs = ctx
        .finished_funcs
        .into_iter()
        .map(|f| {
            let capture_env_inds = func_ordered_comps[f.func_ind]
                .iter()
                .map(|comp| env_indices[&(f.enclosing_scope, comp.scope, comp.comp_ind)])
                .collect();
            ResolvedFunc { capture_env_inds }
        })
        .collect();
    //
    HirResolution {
        vars: resolved_vars,
        funcs,
        // node_env_slots,
        next_label_id: ctx.next_label_id,
        scope_env_comps,
        env_indices,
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
            // ctx.push_scope();                      // <-- matches 1st block_start
            walk_expr(expr, ctx);                 // <-- walks `expr` at the same `node_ind`
            // ctx.push_scope();                      // <-- matches 2nd block_start
            // ctx.pop_scope();                       // <-- matches 2nd block_end
            // ctx.pop_scope();                       // <-- matches 1st block_end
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

            let enclosing_scope = ctx.cur_scope();
            let parent_func = ctx.cur_func();

            ctx.func_stack.push(FuncState {
                func_ind,
                body_scope: ScopeId(0),
                enclosing_scope,
                parent_func,
                direct_captures: HashSet::new(),
            });

            ctx.push_scope();

            let body_scope  = ctx.push_scope();
            ctx.func_stack.last_mut().unwrap().body_scope = body_scope;
            let non_var_len = if *variadic && !params.is_empty() {
                params.len() - 1
            } else {
                params.len()
            };

            // let depth = ctx.func_stack.len() + 1;
            let depth = ctx.func_stack.len();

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







pub fn mark_last_uses(exprs: &mut [HirExpr<'_>], resolution: &HirResolution) {
    if !contains_label_in_current_func(exprs) {
        let mut ctx = LastUseCtx {
            resolution,
            live: HashSet::new(),
            loop_depth: 0,
            var_loop_depth: HashMap::new(),
        };
        collect_var_depths_seq(exprs, 0, &mut ctx.var_loop_depth);
        mark_seq(exprs, &mut ctx);
    }
    mark_nested_funcs_seq(exprs, resolution);
}

struct LastUseCtx<'a> {
    resolution: &'a HirResolution,
    live: HashSet<VarId>,
    loop_depth: usize,
    var_loop_depth: HashMap<VarId, usize>,
}

fn contains_label_in_current_func(exprs: &[HirExpr<'_>]) -> bool {
    exprs.iter().any(|e| match e {
        HirExpr::Label { .. } => true,
        HirExpr::Block(stmts, _) => contains_label_in_current_func(stmts),
        HirExpr::Loop { body, step, .. } => {
            contains_label_in_current_func(body)
                || step.as_ref().is_some_and(|s| contains_label_in_current_func(s))
        }
        HirExpr::IfChain { branches, else_body, .. } => {
            branches.iter().any(|(_, b)| contains_label_in_current_func(b))
                || else_body.as_ref().is_some_and(|b| contains_label_in_current_func(b))
        }
        _ => false,
    })
}

fn collect_var_depths_seq(exprs: &[HirExpr<'_>], depth: usize, out: &mut HashMap<VarId, usize>) {
    for expr in exprs {
        collect_var_depths_expr(expr, depth, out);
    }
}

fn collect_var_depths_expr(expr: &HirExpr<'_>, depth: usize, out: &mut HashMap<VarId, usize>) {
    match expr {
        HirExpr::VarDecl { id, init, .. } => {
            out.insert(*id, depth);
            if let Some(init_expr) = init {
                collect_var_depths_expr(init_expr, depth, out);
            }
        }
        HirExpr::SetLocal { rhs, .. }
        | HirExpr::Unary { expr: rhs, .. }
        | HirExpr::ToString(rhs, _) => collect_var_depths_expr(rhs, depth, out),
        HirExpr::Binary { lhs, rhs, .. } => {
            collect_var_depths_expr(lhs, depth, out);
            collect_var_depths_expr(rhs, depth, out);
        }
        HirExpr::ShortCircuit { terms, .. } => collect_var_depths_seq(terms, depth, out),
        HirExpr::CallMethod { args, .. } => collect_var_depths_seq(args, depth, out),
        HirExpr::CallVal { callee, args, .. } => {
            collect_var_depths_expr(callee, depth, out);
            collect_var_depths_seq(args, depth, out);
        }
        HirExpr::Array(elems, _) => collect_var_depths_seq(elems, depth, out),
        HirExpr::Dict(entries, _) => {
            for (k, v) in entries {
                collect_var_depths_expr(k, depth, out);
                collect_var_depths_expr(v, depth, out);
            }
        }
        HirExpr::GetChain { base, chain } => {
            collect_var_depths_expr(base, depth, out);
            for step in chain {
                collect_var_depths_step(step, depth, out);
            }
        }
        HirExpr::SetChain { base, chain, rhs, .. } => {
            collect_var_depths_expr(base, depth, out);
            for step in chain {
                collect_var_depths_step(step, depth, out);
            }
            collect_var_depths_expr(rhs, depth, out);
        }
        HirExpr::Block(stmts, _) => collect_var_depths_seq(stmts, depth, out),
        HirExpr::IfChain { branches, else_body, .. } => {
            for (cond, body) in branches {
                collect_var_depths_expr(cond, depth, out);
                collect_var_depths_seq(body, depth, out);
            }
            if let Some(eb) = else_body {
                collect_var_depths_seq(eb, depth, out);
            }
        }
        HirExpr::Loop { body, step, .. } => {
            collect_var_depths_seq(body, depth + 1, out);
            if let Some(s) = step {
                collect_var_depths_seq(s, depth + 1, out);
            }
        }
        HirExpr::Return(Some(v), _) => collect_var_depths_expr(v, depth, out),
        HirExpr::Func { var_id: Some(id), .. } => {
            out.insert(*id, depth);
        }
        _ => {}
    }
}

fn collect_var_depths_step(step: &HirAccessStep<'_>, depth: usize, out: &mut HashMap<VarId, usize>) {
    match step {
        HirAccessStep::Index(e, _) => collect_var_depths_expr(e, depth, out),
        HirAccessStep::Call(args, _) | HirAccessStep::CallField(_, args, _) => {
            collect_var_depths_seq(args, depth, out);
        }
        HirAccessStep::FieldName(..) | HirAccessStep::FieldIndex(..) => {}
    }
}

fn mark_nested_funcs_seq(exprs: &mut [HirExpr<'_>], resolution: &HirResolution) {
    for expr in exprs.iter_mut() {
        mark_nested_funcs_expr(expr, resolution);
    }
}

fn mark_nested_funcs_expr(expr: &mut HirExpr<'_>, resolution: &HirResolution) {
    match expr {
        HirExpr::Func { body, .. } => mark_last_uses(body, resolution),
        HirExpr::VarDecl { init: Some(e), .. }
        | HirExpr::SetLocal { rhs: e, .. }
        | HirExpr::Unary { expr: e, .. }
        | HirExpr::ToString(e, _)
        | HirExpr::Return(Some(e), _) => mark_nested_funcs_expr(e, resolution),
        HirExpr::Binary { lhs, rhs, .. } => {
            mark_nested_funcs_expr(lhs, resolution);
            mark_nested_funcs_expr(rhs, resolution);
        }
        HirExpr::ShortCircuit { terms, .. }
        | HirExpr::CallMethod { args: terms, .. }
        | HirExpr::Array(terms, _)
        | HirExpr::Block(terms, _) => mark_nested_funcs_seq(terms, resolution),
        HirExpr::CallVal { callee, args, .. } => {
            mark_nested_funcs_expr(callee, resolution);
            mark_nested_funcs_seq(args, resolution);
        }
        HirExpr::Dict(entries, _) => {
            for (k, v) in entries {
                mark_nested_funcs_expr(k, resolution);
                mark_nested_funcs_expr(v, resolution);
            }
        }
        HirExpr::GetChain { base, chain } => {
            mark_nested_funcs_expr(base, resolution);
            for step in chain {
                mark_nested_funcs_step(step, resolution);
            }
        }
        HirExpr::SetChain { base, chain, rhs, .. } => {
            mark_nested_funcs_expr(base, resolution);
            for step in chain {
                mark_nested_funcs_step(step, resolution);
            }
            mark_nested_funcs_expr(rhs, resolution);
        }
        HirExpr::IfChain { branches, else_body, .. } => {
            for (cond, body) in branches {
                mark_nested_funcs_expr(cond, resolution);
                mark_nested_funcs_seq(body, resolution);
            }
            if let Some(eb) = else_body {
                mark_nested_funcs_seq(eb, resolution);
            }
        }
        HirExpr::Loop { body, step, .. } => {
            mark_nested_funcs_seq(body, resolution);
            if let Some(s) = step {
                mark_nested_funcs_seq(s, resolution);
            }
        }
        _ => {}
    }
}

fn mark_nested_funcs_step(step: &mut HirAccessStep<'_>, resolution: &HirResolution) {
    match step {
        HirAccessStep::Index(e, _) => mark_nested_funcs_expr(e, resolution),
        HirAccessStep::Call(args, _) | HirAccessStep::CallField(_, args, _) => {
            mark_nested_funcs_seq(args, resolution);
        }
        HirAccessStep::FieldName(..) | HirAccessStep::FieldIndex(..) => {}
    }
}

fn mark_seq(stmts: &mut [HirExpr<'_>], ctx: &mut LastUseCtx<'_>) {
    for stmt in stmts.iter_mut().rev() {
        mark_expr(stmt, ctx);
    }
}

fn mark_step(step: &mut HirAccessStep<'_>, ctx: &mut LastUseCtx<'_>) {
    match step {
        HirAccessStep::FieldName(..) | HirAccessStep::FieldIndex(..) => {}
        HirAccessStep::Index(idx_expr, _) => mark_expr(idx_expr, ctx),
        // Arguments are evaluated in reverse order (`args.iter().rev()`), so walk forward in backward pass
        HirAccessStep::Call(args, _) | HirAccessStep::CallField(_, args, _) => {
            for arg in args.iter_mut() {
                mark_expr(arg, ctx);
            }
        }
    }
}

fn mark_expr(expr: &mut HirExpr<'_>, ctx: &mut LastUseCtx<'_>) {
    match expr {
        HirExpr::Nil(_)
        | HirExpr::Void(_)
        | HirExpr::Bool(..)
        | HirExpr::Int(..)
        | HirExpr::Float(..)
        | HirExpr::String(..)
        | HirExpr::Include(..)
        | HirExpr::GlobalConst { .. }
        | HirExpr::Break(..)
        | HirExpr::Continue(..)
        | HirExpr::Label { .. }
        | HirExpr::Goto { .. } => {}

        HirExpr::LocalVar { id, last_use, .. } => {
            let is_unshared_local = matches!(
                ctx.resolution.vars.get(id).map(|v| v.storage),
                Some(VarStorage::Local { .. })
            );
            let same_loop_depth = ctx.var_loop_depth.get(id) == Some(&ctx.loop_depth);
            if is_unshared_local && same_loop_depth && ctx.live.insert(*id) {
                *last_use = true;
            } else {
                ctx.live.insert(*id);
            }
        }

        HirExpr::VarDecl { id, init, .. } => {
            ctx.live.remove(id);
            if let Some(init_expr) = init {
                mark_expr(init_expr, ctx);
            }
        }

        HirExpr::SetLocal { id, rhs, .. } => {
            ctx.live.remove(id);
            mark_expr(rhs, ctx);
        }

        HirExpr::Unary { expr: inner, .. } | HirExpr::ToString(inner, _) => {
            mark_expr(inner, ctx);
        }

        HirExpr::Binary { lhs, rhs, .. } => {
            mark_expr(rhs, ctx);
            mark_expr(lhs, ctx);
        }

        HirExpr::ShortCircuit { terms, .. } => {
            for term in terms.iter_mut().rev() {
                mark_expr(term, ctx);
            }
        }
        HirExpr::CallMethod { args, .. } => {
            for arg in args.iter_mut() {
                mark_expr(arg, ctx);
            }
        }
        HirExpr::CallVal { callee, args, .. } => {
            for arg in args.iter_mut() {
                mark_expr(arg, ctx);
            }
            mark_expr(callee, ctx);
        }
        HirExpr::Array(elems, _) => {
            for elem in elems.iter_mut().rev() {
                mark_expr(elem, ctx);
            }
        }
        HirExpr::Dict(entries, _) => {
            // Lowering evaluates val first, then key, so backward walk visits key then val
            for (key, val) in entries.iter_mut().rev() {
                mark_expr(key, ctx);
                mark_expr(val, ctx);
            }
        }
        HirExpr::GetChain { base, chain } => {
            for step in chain.iter_mut().rev() {
                mark_step(step, ctx);
            }
            mark_expr(base, ctx);
        }
        HirExpr::SetChain {
            base,
            chain,
            compound_op,
            rhs,
            ..
        } => {
            let Some((target_step, prefix_steps)) = chain.split_last_mut() else {
                return;
            };
            let last_call_chain_ind = prefix_steps
                .iter()
                .rposition(|s| matches!(s, HirAccessStep::Call(..) | HirAccessStep::CallField(..)));
            if last_call_chain_ind.is_none() {
                if let HirExpr::LocalVar { id: root_id, .. } = base.as_ref() {
                    // Mutation of root_id keeps it live after rhs if anything reads it later,
                    // and ensures base itself isn't treated as a destructive move.
                    ctx.live.insert(*root_id);
                }
            }
            mark_expr(rhs, ctx);
            if compound_op.is_some() {
                if let HirAccessStep::Index(idx_expr, _) = target_step {
                    mark_expr(idx_expr, ctx);
                }
            }
            if let HirAccessStep::Index(idx_expr, _) = target_step {
                mark_expr(idx_expr, ctx);
            }
            for step in prefix_steps.iter_mut().rev() {
                mark_step(step, ctx);
            }
            mark_expr(base, ctx);
        }
        HirExpr::Block(stmts, _) => mark_seq(stmts, ctx),
        HirExpr::IfChain {
            branches,
            else_body,
            ..
        } => {
            let base_live = ctx.live.clone();
            let mut merged_live = base_live.clone();
            if let Some(eb) = else_body {
                ctx.live = base_live.clone();
                mark_seq(eb, ctx);
                merged_live.extend(&ctx.live);
            }
            for (cond, body) in branches.iter_mut().rev() {
                ctx.live = base_live.clone();
                mark_seq(body, ctx);
                merged_live.extend(&ctx.live);
                ctx.live = merged_live.clone();
                mark_expr(cond, ctx);
                merged_live = ctx.live.clone();
            }
            ctx.live = merged_live;
        }
        HirExpr::Loop { body, step, .. } => {
            ctx.loop_depth += 1;
            if let Some(s) = step {
                mark_seq(s, ctx);
            }
            mark_seq(body, ctx);
            ctx.loop_depth -= 1;
        }
        HirExpr::Return(val, _) => {
            if let Some(v) = val {
                mark_expr(v, ctx);
            }
        }
        HirExpr::Func { var_id, .. } => {
            if let Some(id) = var_id {
                ctx.live.remove(id);
            }
        }
    }
}
