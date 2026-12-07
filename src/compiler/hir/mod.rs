use crate::{
    build::{JmpCond, Loc},
    compiler::ast::Ast,
};

mod error;
mod node;
pub use error::*;
pub use node::*;


struct LowerCtx {
    next_anon_id: usize,
    in_loop_cond_depth: usize,
}

impl LowerCtx {
    fn new() -> Self {
        Self {
            next_anon_id: 1,
            in_loop_cond_depth: 0,
        }
    }

    fn fresh_anon_id(&mut self) -> usize {
        let id = self.next_anon_id;
        self.next_anon_id += 1;
        id
    }
}

pub fn lower_to_ast<'a>(exprs: &[HirExpr<'a>], ast: &mut Ast<'a>) -> Result<(), HirError> {
    let mut ctx = LowerCtx::new();
    lower_seq(exprs, ast, &mut ctx, Loc::one())?;
    ast.check_stack_params_zero()
        .map_err(|e| HirError::from_ast(Loc::one(), e))?;
    Ok(())
}

fn lower_seq<'a>(
    exprs: &[HirExpr<'a>],
    ast: &mut Ast<'a>,
    ctx: &mut LowerCtx,
    empty_loc: Loc,
) -> Result<(), HirError> {
    if exprs.is_empty() {
        ast.set_cur_loc(Some(empty_loc));
        ast.result_void();
        return Ok(());
    }
    for expr in exprs {
        lower_expr(expr, ast, ctx)?;
    }
    Ok(())
}

fn lower_step<'a>(
    step: &AccessStep<'a>,
    ast: &mut Ast<'a>,
    ctx: &mut LowerCtx,
) -> Result<(), HirError> {
    match step {
        AccessStep::FieldName(name, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.stack_param_push();
            ast.result_string(name);
            ast.stack_param_push();
            ast.stack_swap();
            ast.call_method("_field", 2)
                .map_err(|e| HirError::from_ast(*loc, e))?;
        }
        AccessStep::FieldIndex(idx, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.stack_param_push();
            ast.result_int(*idx);
            ast.stack_param_push();
            ast.stack_swap();
            ast.call_method("_field", 2)
                .map_err(|e| HirError::from_ast(*loc, e))?;
        }
        AccessStep::Index(idx_expr, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.stack_param_push();
            lower_expr(idx_expr, ast, ctx)?;
            ast.set_cur_loc(Some(*loc));
            ast.stack_param_push();
            ast.stack_swap();
            ast.call_method("_index", 2)
                .map_err(|e| HirError::from_ast(*loc, e))?;
        }
        AccessStep::Call(args, loc) => {
            let anon_id = Some(ctx.fresh_anon_id());
            ast.set_cur_loc(Some(*loc));
            ast.block_start(None);
            ast.decl_var_start("self", anon_id);
            ast.decl_var_end()
                .map_err(|e| HirError::from_ast(*loc, e))?;

            for arg in args.iter().rev() {
                lower_expr(arg, ast, ctx)?;
                ast.stack_param_push();
            }

            ast.set_cur_loc(Some(*loc));
            ast.get_var("self", anon_id, false)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.call_result(args.len(), None)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        AccessStep::CallField(field_name, args, loc) => {
            let anon_id = Some(ctx.fresh_anon_id());
            ast.set_cur_loc(Some(*loc));
            ast.block_start(None);
            ast.decl_var_start("self", anon_id);
            ast.decl_var_end()
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_start(None);

            for arg in args.iter().rev() {
                lower_expr(arg, ast, ctx)?;
                ast.stack_param_push();
            }

            ast.set_cur_loc(Some(*loc));
            ast.get_var("self", anon_id, false)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.stack_param_push();
            ast.try_call_method(field_name, args.len() + 1)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.to_block_end(JmpCond::NotUndefined, 0)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.stack_dup();
            ast.result_string(field_name);
            ast.stack_param_push();
            ast.stack_swap();
            ast.call_method("_field", 2)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.call_result(args.len() + 1, Some(field_name))
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
    }
    Ok(())
}

fn lower_step_key<'a>(
    step: &AccessStep<'a>,
    ast: &mut Ast<'a>,
    ctx: &mut LowerCtx,
) -> Result<(Loc, bool), HirError> {
    match step {
        AccessStep::FieldName(name, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.result_string(name);
            Ok((*loc, true))
        }
        AccessStep::FieldIndex(idx, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.result_int(*idx);
            Ok((*loc, true))
        }
        AccessStep::Index(idx_expr, loc) => {
            lower_expr(idx_expr, ast, ctx)?;
            Ok((*loc, false))
        }
        AccessStep::Call(_, loc) | AccessStep::CallField(_, _, loc) => {
            Err(HirError::new(*loc, HirErrorType::InvalidSetTarget))
        }
    }
}

fn lower_expr<'a>(
    expr: &HirExpr<'a>,
    ast: &mut Ast<'a>,
    ctx: &mut LowerCtx,
) -> Result<(), HirError> {
    match expr {
        HirExpr::Nil(loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.result_nil();
        }
        HirExpr::Void(loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.result_void();
        }
        HirExpr::Bool(v, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.result_bool(*v);
        }
        HirExpr::Int(v, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.result_int(*v);
        }
        HirExpr::Float(v, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.result_float(*v);
        }
        HirExpr::String(v, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.result_string(v);
        }
        HirExpr::Var(name, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.get_var(name, None, false)
                .map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::Include(path, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.include(path);
        }
        HirExpr::Unary { op, expr, loc } => {
            lower_expr(expr, ast, ctx)?;
            ast.set_cur_loc(Some(*loc));
            ast.stack_param_push();
            ast.call_method(op, 1)
                .map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::Binary { op, lhs, rhs, loc } => {
            lower_expr(lhs, ast, ctx)?;
            ast.stack_param_push();
            lower_expr(rhs, ast, ctx)?;
            ast.set_cur_loc(Some(*loc));
            ast.stack_param_push();
            ast.stack_swap();
            ast.call_method(op, 2)
                .map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::ShortCircuit { is_or, terms, loc } => {
            let cond = if *is_or {
                JmpCond::True
            } else {
                JmpCond::False
            };
            ast.set_cur_loc(Some(*loc));
            ast.block_start(None);
            if let Some((last, init)) = terms.split_last() {
                for term in init {
                    lower_expr(term, ast, ctx)?;
                    ast.set_cur_loc(Some(*loc));
                    ast.to_block_end(cond, 0)
                        .map_err(|e| HirError::from_ast(*loc, e))?;
                }
                lower_expr(last, ast, ctx)?;
                ast.set_cur_loc(Some(*loc));
                ast.to_block_end(cond, 0)
                    .map_err(|e| HirError::from_ast(*loc, e))?;
            }
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::GetChain { base, chain } => {
            lower_expr(base, ast, ctx)?;
            for step in chain {
                lower_step(step, ast, ctx)?;
            }
        }
        HirExpr::SetChain {
            base,
            chain,
            compound_op,
            rhs,
            op_loc,
        } => {
            let Some((target_step, prefix_steps)) = chain.split_last() else {
                return Err(HirError::new(*op_loc, HirErrorType::InvalidSetTarget));
            };
            lower_expr(base, ast, ctx)?;
            let last_call_ind = prefix_steps
                .iter()
                .rposition(|s| matches!(s, AccessStep::Call(_,_) | AccessStep::CallField(_, _, _)))
                .unwrap_or(0);
            let has_intermediate = !prefix_steps.is_empty();
            if has_intermediate {
                for step in &prefix_steps[last_call_ind..] {
                    ast.stack_param_push();
                    lower_step(step, ast, ctx)?;
                }
            }
            if has_intermediate {
                ast.stack_param_push(); // dup
            }
            ast.stack_param_push(); // self
            if compound_op.is_some() {
                ast.stack_param_push(); // dup self to read previous value
            }
            let (target_loc, is_field) = lower_step_key(target_step, ast, ctx)?;
            if compound_op.is_some() {
                ast.stack_param_push();
            }
            lower_expr(rhs, ast, ctx)?;
            let method = if is_field { "_field" } else { "_index" };
            ast.stack_param_push();
            if let Some(func) = compound_op {
                ast.stack_swap();
                ast.set_cur_loc(Some(*op_loc));
                ast.call_method(func, 2)
                    .map_err(|e| HirError::from_ast(*op_loc, e))?;
                ast.stack_param_push();
            }
            ast.set_cur_loc(Some(target_loc));
            ast.stack_rot_left();
            ast.call_method(method, 3)
                .map_err(|e| HirError::from_ast(target_loc, e))?;
            // Reverse writeback over earlier non-call steps in the chain
            for (i, step) in prefix_steps.iter().enumerate().rev() {
                if matches!(step, AccessStep::Call(_,_) | AccessStep::CallField(_, _, _)) {
                    break;
                }
                if i != 0 {
                    ast.stack_swap();
                    ast.stack_dup();
                    ast.stack_rot_left();
                }
                let (wb_loc, wb_is_field) = lower_step_key(step, ast, ctx)?;
                let wb_method = if wb_is_field { "_field" } else { "_index" };
                ast.set_cur_loc(Some(wb_loc));
                ast.stack_param_push();
                ast.stack_rot_left();
                ast.try_call_method(wb_method, 3)
                    .map_err(|e| HirError::from_ast(wb_loc, e))?;
                ast.pop_params(3)
                    .map_err(|e| HirError::from_ast(wb_loc, e))?;
            }
        }
        HirExpr::VarDecl { name, init, loc } => {
            if let Some(init_expr) = init {
                lower_expr(init_expr, ast, ctx)?;
                ast.set_cur_loc(Some(*loc));
                ast.decl_var_start(name, None);
                ast.decl_var_end()
                    .map_err(|e| HirError::from_ast(*loc, e))?;
                ast.set_var(name, None)
                    .map_err(|e| HirError::from_ast(*loc, e))?;
            } else {
                ast.set_cur_loc(Some(*loc));
                ast.result_nil();
                ast.decl_var_start(name, None);
                ast.decl_var_end()
                    .map_err(|e| HirError::from_ast(*loc, e))?;
            }
        }
        HirExpr::SetVar {
            name,
            compound_op,
            rhs,
            loc,
        } => {
            lower_expr(rhs, ast, ctx)?;
            ast.set_cur_loc(Some(*loc));
            if let Some(func) = compound_op {
                ast.stack_param_push();
                ast.get_var(name, None, false)
                    .map_err(|e| HirError::from_ast(*loc, e))?;
                ast.stack_param_push();
                ast.call_method(func, 2)
                    .map_err(|e| HirError::from_ast(*loc, e))?;
            }
            ast.set_var(name, None)
                .map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::Block(stmts, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.block_start(None);
            lower_seq(stmts, ast, ctx, *loc)?;
            ast.set_cur_loc(Some(*loc));
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::IfChain {
            branches,
            else_body,
            loc,
        } => {
            ast.set_cur_loc(Some(*loc));
            ast.block_start(None);
            for (cond, body) in branches {
                ast.block_start(None);
                lower_expr(cond, ast, ctx)?;
                ast.set_cur_loc(Some(*loc));
                ast.to_block_end(JmpCond::False, 0)
                    .map_err(|e| HirError::from_ast(*loc, e))?;
                lower_seq(body, ast, ctx, *loc)?;
                ast.set_cur_loc(Some(*loc));
                ast.to_block_end(JmpCond::None, 1)
                    .map_err(|e| HirError::from_ast(*loc, e))?;
                ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
            }
            if let Some(else_stmts) = else_body {
                lower_seq(else_stmts, ast, ctx, *loc)?;
            } else {
                ast.set_cur_loc(Some(*loc));
                ast.result_void();
            }
            ast.set_cur_loc(Some(*loc));
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::While { cond, body, loc } => {
            let anon_id = Some(ctx.fresh_anon_id());
            ast.set_cur_loc(Some(*loc));
            ast.block_start(None);
            ast.result_void();
            ast.decl_var_start("r", anon_id);
            ast.decl_var_end()
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_start(Some("loop"));
            ctx.in_loop_cond_depth += 1;
            let cond_res = lower_expr(cond, ast, ctx);
            ctx.in_loop_cond_depth -= 1;
            cond_res?;
            ast.set_cur_loc(Some(*loc));
            ast.stack_param_push();
            ast.call_method("not", 1)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.to_block_end(JmpCond::True, 0)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.result_void();
            lower_seq(body, ast, ctx, *loc)?;
            ast.set_cur_loc(Some(*loc));
            ast.set_var("r", anon_id)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.to_block_start(JmpCond::None, 0)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
            ast.get_var("r", anon_id, false)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::Loop { body, loc } => {
            let anon_id = Some(ctx.fresh_anon_id());
            ast.set_cur_loc(Some(*loc));
            ast.block_start(None);
            ast.result_void();
            ast.decl_var_start("r", anon_id);
            ast.decl_var_end()
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_start(Some("loop"));
            ast.result_void();
            lower_seq(body, ast, ctx, *loc)?;
            ast.set_cur_loc(Some(*loc));
            ast.set_var("r", anon_id)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.to_block_start(JmpCond::None, 0)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
            ast.get_var("r", anon_id, false)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::ForRange {
            var,
            from,
            to,
            inclusive,
            body,
            loc,
        } => {
            let anon_id = Some(ctx.fresh_anon_id());
            let cmp_func = if *inclusive { "le" } else { "lt" };
            ast.set_cur_loc(Some(*loc));
            ast.block_start(None);
            ast.decl_var_start(var, None);
            lower_expr(to, ast, ctx)?;
            ast.set_cur_loc(Some(*loc));
            ast.decl_var_start("n", anon_id);
            ast.decl_var_end()
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.result_void();
            ast.decl_var_start("r", anon_id);
            ast.decl_var_end()
                .map_err(|e| HirError::from_ast(*loc, e))?;
            lower_expr(from, ast, ctx)?;
            ast.set_cur_loc(Some(*loc));
            ast.decl_var_end()
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_start(Some("loop"));
            ast.block_start(None);
            ast.get_var("n", anon_id, false)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.stack_param_push();
            ast.get_var(var, None, false)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.stack_param_push();
            ast.call_method(cmp_func, 2)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.to_block_end(JmpCond::False, 1)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.result_void();
            lower_seq(body, ast, ctx, *loc)?;
            ast.set_cur_loc(Some(*loc));
            ast.set_var("r", anon_id)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
            ast.result_int(1.into());
            ast.stack_param_push();
            ast.get_var(var, None, false)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.stack_param_push();
            ast.call_method("add", 2)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.set_var(var, None)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.to_block_start(JmpCond::None, 0)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
            ast.get_var("r", anon_id, false)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::Break(loc) => {
            let skip = usize::from(ctx.in_loop_cond_depth > 0);
            ast.set_cur_loc(Some(*loc));
            let found = ast
                .to_label_block_end(JmpCond::None, "loop", skip)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            if !found {
                return Err(HirError::new(
                    *loc,
                    HirErrorType::BreakNotInLoop,
                ));
            }
        }
        HirExpr::Continue(loc) => {
            let skip = usize::from(ctx.in_loop_cond_depth > 0);
            ast.set_cur_loc(Some(*loc));
            let found = ast
                .to_label_block_start(JmpCond::None, "loop", skip)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            if !found {
                return Err(HirError::new(
                    *loc,
                    HirErrorType::ContinueNotInLoop,
                ));
            }
        }
        HirExpr::Return(val, loc) => {
            if let Some(v) = val {
                lower_expr(v, ast, ctx)?;
            } else {
                ast.set_cur_loc(Some(*loc));
                ast.result_void();
            }
            ast.set_cur_loc(Some(*loc));
            let found = ast
                .to_label_block_end(JmpCond::None, "func", 0)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            if !found {
                return Err(HirError::new(
                    *loc,
                    HirErrorType::ReturnNotInFunc,
                ));
            }
        }
        HirExpr::Label(name, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.label(name, None);
        }
        HirExpr::Goto(name, loc) => {
            ast.set_cur_loc(Some(*loc));
            ast.goto(JmpCond::None, name, None);
        }
        HirExpr::Func {
            name,
            params,
            variadic,
            body,
            loc,
        } => {
            ast.set_cur_loc(Some(*loc));
            ast.func_start(params.clone(), *variadic, *name)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_start(Some("func"));
            lower_seq(body, ast, ctx, *loc)?;
            ast.set_cur_loc(Some(*loc));
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
            ast.func_end().map_err(|e| HirError::from_ast(*loc, e))?;
            if let Some(fn_name) = name {
                ast.decl_var_start(fn_name, None);
                ast.decl_var_end()
                    .map_err(|e| HirError::from_ast(*loc, e))?;
            }
        }
        HirExpr::CallFunc { name, args, loc } => {
            for arg in args.iter().rev() {
                lower_expr(arg, ast, ctx)?;
                ast.stack_param_push();
            }
            ast.set_cur_loc(Some(*loc));
            ast.call_var_or_method(name, args.len(), None)
                .map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::CallVal { callee, args, loc } => {
            let anon_id = Some(ctx.fresh_anon_id());
            lower_expr(callee, ast, ctx)?;
            ast.set_cur_loc(Some(*loc));
            ast.block_start(None);
            ast.decl_var_start("self", anon_id);
            ast.decl_var_end()
                .map_err(|e| HirError::from_ast(*loc, e))?;
            for arg in args.iter().rev() {
                lower_expr(arg, ast, ctx)?;
                ast.stack_param_push();
            }
            ast.set_cur_loc(Some(*loc));
            ast.get_var("self", anon_id, false)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.call_result(args.len(), None)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::Array(elems, loc) => {
            let anon_id = Some(ctx.fresh_anon_id());
            ast.set_cur_loc(Some(*loc));
            ast.block_start(None);
            ast.call_method("array", 0)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.decl_var_start("d", anon_id);
            ast.decl_var_end()
                .map_err(|e| HirError::from_ast(*loc, e))?;
            for elem in elems {
                lower_expr(elem, ast, ctx)?;
                ast.set_cur_loc(Some(*loc));
                ast.stack_param_push();
                ast.get_var("d", anon_id, false)
                    .map_err(|e| HirError::from_ast(*loc, e))?;
                ast.stack_param_push();
                ast.call_method("push", 2)
                    .map_err(|e| HirError::from_ast(*loc, e))?;
            }
            ast.set_cur_loc(Some(*loc));
            ast.get_var("d", anon_id, false)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::Dict(entries, loc) => {
            let anon_id = Some(ctx.fresh_anon_id());
            ast.set_cur_loc(Some(*loc));
            ast.block_start(None);
            ast.call_method("dict", 0)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.decl_var_start("d", anon_id);
            ast.decl_var_end()
                .map_err(|e| HirError::from_ast(*loc, e))?;
            for (key, val) in entries {
                lower_expr(val, ast, ctx)?;
                ast.stack_param_push();
                lower_expr(key, ast, ctx)?;
                ast.set_cur_loc(Some(*loc));
                ast.stack_param_push();
                ast.get_var("d", anon_id, false)
                    .map_err(|e| HirError::from_ast(*loc, e))?;
                ast.stack_param_push();
                ast.call_method("insert", 3)
                    .map_err(|e| HirError::from_ast(*loc, e))?;
            }
            ast.set_cur_loc(Some(*loc));
            ast.get_var("d", anon_id, false)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::Format {
            has_prefix,
            items,
            extra_args,
            loc,
        } => {
            ast.set_cur_loc(Some(*loc));
            ast.result_string("");
            for item in items {
                match item {
                    FormatArg::Text(t) => {
                        ast.set_cur_loc(Some(*loc));
                        ast.stack_param_push();
                        ast.result_string(t);
                        ast.stack_param_push();
                        ast.stack_swap();
                        ast.call_method("add", 2)
                            .map_err(|e| HirError::from_ast(*loc, e))?;
                    }
                    FormatArg::Positional { expr, loc: ploc } => {
                        ast.stack_param_push();
                        lower_expr(expr, ast, ctx)?;
                        ast.set_cur_loc(Some(*ploc));
                        ast.stack_param_push();
                        ast.call_method("string", 1)
                            .map_err(|e| HirError::from_ast(*ploc, e))?;
                        ast.stack_param_push();
                        ast.stack_swap();
                        ast.call_method("add", 2)
                            .map_err(|e| HirError::from_ast(*ploc, e))?;
                    }
                    FormatArg::Var {
                        name,
                        loc: vloc,
                        chain,
                    } => {
                        ast.set_cur_loc(Some(*vloc));
                        ast.stack_param_push();
                        ast.get_var(name, None, chain.is_empty())
                            .map_err(|e| HirError::from_ast(*vloc, e))?;
                        if chain.is_empty() {
                            ast.block_start(None);
                            ast.block_start(None);
                            ast.to_block_end(JmpCond::Undefined, 0)
                                .map_err(|e| HirError::from_ast(*vloc, e))?;
                            ast.stack_param_push();
                            ast.call_method("string", 1)
                                .map_err(|e| HirError::from_ast(*vloc, e))?;
                            ast.to_block_end(JmpCond::None, 1)
                                .map_err(|e| HirError::from_ast(*vloc, e))?;
                            ast.block_end().map_err(|e| HirError::from_ast(*vloc, e))?;
                            ast.result_string("undefined");
                            ast.block_end().map_err(|e| HirError::from_ast(*vloc, e))?;
                        } else {
                            for a in chain {
                                ast.stack_param_push();
                                match a {
                                    FormatAccess::Field(field_type, floc) => {
                                        match field_type {
                                            FormatFieldType::Index(x) => ast.result_int((*x).into()),
                                            FormatFieldType::Name(x) => ast.result_string(x),
                                        }
                                        ast.set_cur_loc(Some(*floc));
                                        ast.stack_param_push();
                                        ast.stack_swap();
                                        ast.call_method("_field", 2)
                                            .map_err(|e| HirError::from_ast(*floc, e))?;
                                    }
                                    FormatAccess::Index(x, iloc) => {
                                        ast.set_cur_loc(Some(*iloc));
                                        ast.result_int((*x).into());
                                        ast.stack_param_push();
                                        ast.stack_swap();
                                        ast.call_method("_index", 2)
                                            .map_err(|e| HirError::from_ast(*iloc, e))?;
                                    }
                                }
                            }
                            ast.set_cur_loc(Some(*vloc));
                            ast.stack_param_push();
                            ast.call_method("string", 1)
                                .map_err(|e| HirError::from_ast(*vloc, e))?;
                        }
                        ast.set_cur_loc(Some(*vloc));
                        ast.stack_param_push();
                        ast.stack_swap();
                        ast.call_method("add", 2)
                            .map_err(|e| HirError::from_ast(*vloc, e))?;
                    }
                }
            }
            for (i, arg) in extra_args.iter().enumerate() {
                if *has_prefix || i > 0 {
                    ast.set_cur_loc(Some(*loc));
                    ast.stack_param_push();
                    ast.result_string(" ");
                    ast.stack_param_push();
                    ast.stack_swap();
                    ast.call_method("add", 2)
                        .map_err(|e| HirError::from_ast(*loc, e))?;
                }
                ast.stack_param_push();
                lower_expr(arg, ast, ctx)?;
                ast.set_cur_loc(Some(*loc));
                ast.stack_param_push();
                ast.call_method("string", 1)
                    .map_err(|e| HirError::from_ast(*loc, e))?;
                ast.stack_param_push();
                ast.stack_swap();
                ast.call_method("add", 2)
                    .map_err(|e| HirError::from_ast(*loc, e))?;
            }
        }
        HirExpr::Print { expr, newline, loc } => {
            lower_expr(expr, ast, ctx)?;
            ast.set_cur_loc(Some(*loc));
            ast.stack_param_push();
            ast.call_method("stdout", 1)
                .map_err(|e| HirError::from_ast(*loc, e))?;
            if *newline {
                ast.result_string("\n");
                ast.stack_param_push();
                ast.call_method("stdout", 1)
                    .map_err(|e| HirError::from_ast(*loc, e))?;
            }
        }
    }
    Ok(())
}
