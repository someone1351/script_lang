use crate::compiler::lir::AnonIdGen;
use crate::build::{JmpCond, Loc};
use crate::compiler::lir::Lir;
mod error;
mod format;
mod node;

pub use error::*;
pub use format::*;
pub use node::*;

struct LowerCtx {
    anon_gen: AnonIdGen,
    in_loop_cond_depth: usize,
}

impl LowerCtx {
    fn new() -> Self {
        Self {
            anon_gen: AnonIdGen::new(),
            in_loop_cond_depth: 0,
        }
    }
}

pub fn lower_to_lir<'a>(exprs: &[AstExpr<'a>], lir: &mut Lir<'a>) -> Result<(), AstError> {
    let mut ctx = LowerCtx::new();
    lower_seq(exprs, lir, &mut ctx)?;
    Ok(())
}

fn lower_seq<'a>(exprs: &[AstExpr<'a>], lir: &mut Lir<'a>, ctx: &mut LowerCtx,) -> Result<(), AstError> {
    if exprs.is_empty() {
        lir.result_void();
        return Ok(());
    }

    for expr in exprs {
        lower_expr(expr, lir, ctx)?;
    }

    Ok(())
}

fn lower_step<'a>(step: &AccessStep<'a>, lir: &mut Lir<'a>, ctx: &mut LowerCtx,) -> Result<(), AstError> {
    match step {
        AccessStep::FieldName(name, loc) => {
            lir.stack_param_push(*loc);
            lir.result_string(name, *loc);
            lir.stack_param_push(*loc);
            lir.stack_swap(*loc);
            lir.call_method("_field", 2, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AccessStep::FieldIndex(idx, loc) => {
            lir.stack_param_push(*loc);
            lir.result_int(*idx);
            lir.stack_param_push(*loc);
            lir.stack_swap(*loc);
            lir.call_method("_field", 2, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AccessStep::Index(idx_expr, loc) => {
            lir.stack_param_push(*loc);

            lower_expr(idx_expr, lir, ctx)?;

            lir.stack_param_push(*loc);
            lir.stack_swap(*loc);
            lir.call_method("_index", 2, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AccessStep::Call(args, loc) => {
            let self_var = ctx.anon_gen.next_id();

            //
            lir.block_start(None, *loc);

            //
            lir.decl_anon_var(self_var, *loc);

            for arg in args.iter().rev() {
                lower_expr(arg, lir, ctx)?;
                lir.stack_param_push(*loc);
            }

            lir.get_anon_var(self_var, *loc);
            lir.call_result(args.len(), None, *loc).map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AccessStep::CallField(field_name, args, loc) => {
            let self_var = ctx.anon_gen.next_id();

            //
            lir.block_start(None, *loc);

            //
            lir.decl_anon_var(self_var, *loc);

            //
            lir.block_start(None, *loc);

            //
            for arg in args.iter().rev() {
                lower_expr(arg, lir, ctx)?;
                lir.stack_param_push(*loc);
            }

            lir.get_anon_var(self_var, *loc);
            lir.stack_param_push(*loc);
            lir.try_call_method(field_name, args.len() + 1, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            lir.to_block_end(JmpCond::NotUndefined, 0, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            lir.result_string(field_name, *loc);
            lir.stack_param_push(*loc);
            lir.stack_swap(*loc);
            lir.call_method("_field", 2, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            lir.call_result(args.len(), Some(field_name), *loc).map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
        }
    }
    Ok(())
}

fn lower_step_key<'a>(step: &AccessStep<'a>, lir: &mut Lir<'a>, ctx: &mut LowerCtx,) -> Result<(Loc, bool), AstError> {
    match step {
        AccessStep::FieldName(name, loc) => {
            lir.result_string(name, *loc);
            Ok((*loc, true))
        }
        AccessStep::FieldIndex(idx, loc) => {
            lir.result_int(*idx);
            Ok((*loc, true))
        }
        AccessStep::Index(idx_expr, loc) => {
            lower_expr(idx_expr, lir, ctx)?;
            Ok((*loc, false))
        }
        AccessStep::Call(_, loc) | AccessStep::CallField(_, _, loc) => {
            Err(AstError::new(*loc, AstErrorType::InvalidSetTarget))
        }
    }
}
fn lower_expr<'a>(expr: &AstExpr<'a>, lir: &mut Lir<'a>, ctx: &mut LowerCtx,) -> Result<(), AstError> {
    match expr {
        AstExpr::Nil(_) => {
            lir.result_nil();
        }
        AstExpr::Void(_) => {
            lir.result_void();
        }
        AstExpr::Bool(v, _) => {
            lir.result_bool(*v);
        }
        AstExpr::Int(v, _) => {
            lir.result_int(*v);
        }
        AstExpr::Float(v, _) => {
            lir.result_float(*v);
        }
        AstExpr::String(v, loc) => {
            lir.result_string(v, *loc);
        }
        AstExpr::Var(name, loc) => {
            lir.get_var(name, false, *loc);
        }
        AstExpr::Include(path, loc) => {
            lir.include(path, *loc);
        }
        AstExpr::Unary { op, expr, loc } => {
            lower_expr(expr, lir, ctx)?;

            lir.stack_param_push(*loc);
            lir.call_method(op, 1, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AstExpr::Binary { op, lhs, rhs, loc } => {
            lower_expr(lhs, lir, ctx)?;

            lir.stack_param_push(*loc);

            lower_expr(rhs, lir, ctx)?;

            lir.stack_param_push(*loc);
            lir.stack_swap(*loc);
            lir.call_method(op, 2, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AstExpr::ShortCircuit { is_or, terms, loc } => {
            let cond = if *is_or {JmpCond::True} else {JmpCond::False};

            //
            lir.block_start(None, *loc);

            //
            if let Some((last, init)) = terms.split_last() {
                for term in init {
                    lower_expr(term, lir, ctx)?;
                    lir.to_block_end(cond, 0, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
                }

                lower_expr(last, lir, ctx)?;
            }

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AstExpr::GetChain { base, chain } => {
            lower_expr(base, lir, ctx)?;

            for step in chain {
                lower_step(step, lir, ctx)?;
            }
        }
        AstExpr::SetChain {base,chain,compound_op,rhs,op_loc,} => {
            let Some((target_step, prefix_steps)) = chain.split_last() else {
                return Err(AstError::new(*op_loc, AstErrorType::InvalidSetTarget));
            };

            let last_call_chain_ind = prefix_steps.iter().rposition(|s| {
                matches!(s, AccessStep::Call(_, _) | AccessStep::CallField(_, _, _))
            });

            let wb_start = last_call_chain_ind.map(|i| i + 1).unwrap_or(0);

            //self
            lower_expr(base, lir, ctx)?;

            //gets/calls up to last call
            for step in &prefix_steps[..wb_start] {
                lower_step(step, lir, ctx)?;
            }

            // Evaluate intermediate steps while keeping parent container & key on the param stack for writeback
            for step in &prefix_steps[wb_start..] {
                let (step_loc, is_field) = match step {
                    AccessStep::FieldName(_, l) | AccessStep::FieldIndex(_, l) => (*l, true),
                    AccessStep::Index(_, l) => (*l, false),
                    _ => unreachable!(),
                };

                let func = if is_field { "_field" } else { "_index" };

                lir.stack_param_push(step_loc); //container (for writeback)
                lir.stack_param_push(step_loc); //container (for get)

                lower_step_key(step, lir, ctx)?; //key

                lir.stack_param_push(step_loc); //key (for writeback)
                lir.stack_param_push(step_loc); //key (for get)
                lir.stack_rot_left(step_loc);

                //(container, key)
                lir.call_method(func, 2, step_loc).map_err(|e| AstError::from_lir(step_loc, e))?; //get, result = next container
            }

            // Evaluate final target key, optional compound op, and RHS
            lir.stack_param_push(*op_loc); // target container (for set)

            if compound_op.is_some() {
                lir.stack_param_push(*op_loc); // target container dup (for get)
            }

            let (target_loc, is_field) = lower_step_key(target_step, lir, ctx)?; //target key
            let end_field_func = if is_field { "_field" } else { "_index" };

            lir.stack_param_push(target_loc); //target key (for set)

            if compound_op.is_some() {
                lir.stack_param_push(target_loc); //target key (for get)
                lir.stack_rot_left(target_loc);

                //(target_container, target_key)
                lir.call_method(end_field_func, 2, target_loc).map_err(|e| AstError::from_lir(target_loc, e))?; //result = cur_val
                lir.stack_param_push(target_loc); //cur_val (for compound op)
            }

            lower_expr(rhs, lir, ctx)?; //eval rhs

            if let Some(op_method) = compound_op {
                lir.stack_param_push(*op_loc); //rhs (for compound op)
                lir.stack_swap(*op_loc);

                //(current_value, rhs_value)
                lir.call_method(op_method, 2, *op_loc).map_err(|e| AstError::from_lir(*op_loc, e))?; //op(cur_val,rhs)
            }

            lir.stack_param_push(target_loc); //cur_val or op(cur_val,rhs)
            lir.stack_swap(target_loc);
            lir.stack_rot_left(target_loc);

            //(target_container, target_key, new_value)
            lir.call_method(end_field_func, 3, target_loc).map_err(|e| AstError::from_lir(target_loc, e))?; //set target container, returnss void (stop) or updated target container

            // Write back modified copies up the chain; stop early if a setter mutates in-place (returns Void)
            let wb_end_label = ctx.anon_gen.next_id();

            for step in prefix_steps[wb_start..].iter().rev() {
                let (field_loc, is_field) = match step {
                    AccessStep::FieldName(_, l) | AccessStep::FieldIndex(_, l) => (*l, true),
                    AccessStep::Index(_, l) => (*l, false),
                    _ => unreachable!(),
                };

                let func = if is_field { "_field" } else { "_index" };

                lir.anon_goto(JmpCond::Void, wb_end_label, field_loc);
                lir.stack_param_push(field_loc); //updated target container
                lir.stack_swap(field_loc);
                lir.stack_rot_left(field_loc);

                //(parent_container, step_key, updated_child_container)
                lir.call_method(func, 3, field_loc).map_err(|e| AstError::from_lir(field_loc, e))?; //result = updated_container or void(stop)
            }

            if last_call_chain_ind.is_none() {
                if let AstExpr::Var(root_name, root_loc) = base.as_ref() {
                    lir.anon_goto(JmpCond::Void, wb_end_label, *root_loc);
                    lir.set_var_ext(root_name, true, true, *root_loc); //set root
                }
            }

            lir.anon_label(wb_end_label, *op_loc);
        }
        AstExpr::VarDecl { name, init, loc } => {
            let mut no_writeback = false;

            if let Some(init_expr) = init {
                no_writeback = matches!(init_expr.as_ref(), AstExpr::Array(_, _) | AstExpr::Dict(_, _) );
                lower_expr(init_expr, lir, ctx)?;
            } else {
                lir.result_nil();
            }

            lir.decl_var_start_ext(name, no_writeback);
            lir.decl_var_end(*loc).map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AstExpr::SetVar {name,compound_op,rhs,name_loc,op_loc,} => {
            lower_expr(rhs, lir, ctx)?;

            if let Some(func) = compound_op {
                lir.stack_param_push(*op_loc);
                lir.get_var(name, false, *name_loc);
                lir.stack_param_push(*name_loc);
                lir.call_method(func, 2, *op_loc).map_err(|e| AstError::from_lir(*op_loc, e))?;
            }

            lir.set_var(name, *name_loc);
        }
        AstExpr::Block(stmts, loc) => {
            //
            lir.block_start(None, *loc);

            //
            lower_seq(stmts, lir, ctx)?;

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AstExpr::IfChain {branches,else_body,loc,} => {
            //
            lir.block_start(None, *loc);

            //
            for (cond, body) in branches {
                //
                lir.block_start(None, *loc);

                //
                lower_expr(cond, lir, ctx)?;

                lir.to_block_end(JmpCond::False, 0, *loc).map_err(|e| AstError::from_lir(*loc, e))?;

                lower_seq(body, lir, ctx)?;

                lir.to_block_end(JmpCond::None, 1, *loc).map_err(|e| AstError::from_lir(*loc, e))?;

                //
                lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
            }

            if let Some(else_stmts) = else_body {
                lower_seq(else_stmts, lir, ctx)?;
            } else {
                lir.result_void();
            }

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AstExpr::While { cond, body, loc } => {
            let r_val = ctx.anon_gen.next_id();

            //
            lir.block_start(None, *loc);

            //
            lir.result_void();
            lir.decl_anon_var(r_val, *loc);

            //
            lir.block_start(Some("loop"), *loc);

            ctx.in_loop_cond_depth += 1;

            let cond_res = lower_expr(cond, lir, ctx);

            ctx.in_loop_cond_depth -= 1;
            cond_res?;

            lir.stack_param_push(*loc);
            lir.call_method("not", 1, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            lir.to_block_end(JmpCond::True, 0, *loc).map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.block_start(Some("continue"), *loc);

            //
            lir.result_void();

            lower_seq(body, lir, ctx)?;

            lir.set_anon_var(r_val, *loc);

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.to_block_start(JmpCond::None, 0, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
            lir.get_anon_var(r_val, *loc);

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
        }

        AstExpr::Loop { body, loc } => {
            let r_val = ctx.anon_gen.next_id();

            //
            lir.block_start(None, *loc);

            //
            lir.result_void();
            lir.decl_anon_var(r_val, *loc);

            //
            lir.block_start(Some("loop"), *loc);
            lir.block_start(Some("continue"), *loc);

            //
            lir.result_void();

            lower_seq(body, lir, ctx)?;

            lir.set_anon_var(r_val, *loc);

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.to_block_start(JmpCond::None, 0, *loc).map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.get_anon_var(r_val, *loc);

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
        }

        AstExpr::ForRange {var,from,to,inclusive,body,loc,} => {
            let r_val = ctx.anon_gen.next_id();
            let n_val = ctx.anon_gen.next_id();
            let cmp_func = if *inclusive { "le" } else { "lt" };

            //
            lir.block_start(None, *loc);

            //
            lir.decl_var_start(var);

            lower_expr(to, lir, ctx)?;

            lir.decl_anon_var(n_val, *loc);
            lir.result_void();
            lir.decl_anon_var(r_val, *loc);

            lower_expr(from, lir, ctx)?;

            lir.decl_var_end(*loc).map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.block_start(Some("loop"), *loc);
            lir.block_start(Some("continue"), *loc);

            //
            lir.get_anon_var(n_val, *loc);
            lir.stack_param_push(*loc);
            lir.get_var(var, false, *loc);
            lir.stack_param_push(*loc);
            lir.call_method(cmp_func, 2, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            lir.to_block_end(JmpCond::False, 1, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            lir.result_void();

            lower_seq(body, lir, ctx)?;

            lir.set_anon_var(r_val, *loc);

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.result_int(1);
            lir.stack_param_push(*loc);
            lir.get_var(var, false, *loc);
            lir.stack_param_push(*loc);
            lir.call_method("add", 2, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            lir.set_var(var, *loc);
            lir.to_block_start(JmpCond::None, 0, *loc).map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.get_anon_var(r_val, *loc);

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AstExpr::Break(loc) => {
            let skip = usize::from(ctx.in_loop_cond_depth > 0);
            let found = lir.to_label_block_end(JmpCond::None, "loop", skip, *loc).map_err(|e| AstError::from_lir(*loc, e))?;

            if !found {
                return Err(AstError::new(*loc, AstErrorType::BreakNotInLoop));
            }
        }
        AstExpr::Continue(loc) => {
            let found = lir.to_label_block_end(JmpCond::None, "continue", 0, *loc).map_err(|e| AstError::from_lir(*loc, e))?;

            if !found {
                return Err(AstError::new(*loc, AstErrorType::ContinueNotInLoop));
            }
        }
        AstExpr::Return(val, loc) => {
            if let Some(v) = val {
                lower_expr(v, lir, ctx)?;
            } else {
                lir.result_void();
            }

            let found = lir.to_label_block_end(JmpCond::None, "func", 0, *loc).map_err(|e| AstError::from_lir(*loc, e))?;

            if !found {
                return Err(AstError::new(*loc, AstErrorType::ReturnNotInFunc));
            }
        }
        AstExpr::Label(name, loc) => {
            lir.label(name, *loc);
        }
        AstExpr::Goto(name, loc) => {
            lir.goto(JmpCond::None, name, *loc);
        }
        AstExpr::Func {name,params,variadic,body,loc,} => {
            lir.func_start(params.clone(), *variadic, *name, *loc).map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.block_start(Some("func"), *loc);

            //
            lower_seq(body, lir, ctx)?;

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.func_end().map_err(|e| AstError::from_lir(*loc, e))?;

            if let Some(fn_name) = name {
                lir.decl_var_start(fn_name);
                lir.decl_var_end(*loc).map_err(|e| AstError::from_lir(*loc, e))?;
            }
        }
        AstExpr::CallFunc { name, args, loc } => {
            for arg in args.iter().rev() {
                lower_expr(arg, lir, ctx)?;
                lir.stack_param_push(*loc);
            }

            lir.call_var_or_method(name, args.len(), *loc).map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AstExpr::CallVal { callee, args, loc } => {
            let self_var = ctx.anon_gen.next_id();

            lower_expr(callee, lir, ctx)?;

            //
            lir.block_start(None, *loc);

            //
            lir.decl_anon_var(self_var, *loc);

            for arg in args.iter().rev() {
                lower_expr(arg, lir, ctx)?;
                lir.stack_param_push(*loc);
            }

            lir.get_anon_var(self_var, *loc);
            lir.call_result(args.len(), None, *loc).map_err(|e| AstError::from_lir(*loc, e))?;

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AstExpr::Array(elems, loc) => {
            let d_var = ctx.anon_gen.next_id();

            //
            lir.block_start(None, *loc);

            //
            lir.call_method("array", 0, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            lir.decl_anon_var(d_var, *loc);

            for elem in elems {
                lower_expr(elem, lir, ctx)?;

                lir.stack_param_push(*loc);
                lir.get_anon_var(d_var, *loc);
                lir.stack_param_push(*loc);
                lir.call_method("push", 2, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            }

            lir.get_anon_var(d_var, *loc);

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AstExpr::Dict(entries, loc) => {
            let d_var = ctx.anon_gen.next_id();

            //
            lir.block_start(None, *loc);

            //
            lir.call_method("dict", 0, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            lir.decl_anon_var(d_var, *loc);

            for (key, val) in entries {
                lower_expr(val, lir, ctx)?;

                lir.stack_param_push(*loc);

                lower_expr(key, lir, ctx)?;

                lir.stack_param_push(*loc);
                lir.get_anon_var(d_var, *loc);
                lir.stack_param_push(*loc);
                lir.call_method("insert", 3, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            }

            lir.get_anon_var(d_var, *loc);

            //
            lir.block_end().map_err(|e| AstError::from_lir(*loc, e))?;
        }
        AstExpr::Format {has_prefix,items,extra_args,loc,} => {
            lir.result_string("", *loc);

            for item in items {
                match item {
                    FormatArg::Text(t) => {
                        lir.stack_param_push(*loc);
                        lir.result_string(t, *loc);
                        lir.stack_param_push(*loc);
                        lir.stack_swap(*loc);
                        lir.call_method("add", 2, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
                    }
                    FormatArg::Positional { expr, loc: ploc } => {
                        lir.stack_param_push(*ploc);

                        lower_expr(expr, lir, ctx)?;

                        lir.stack_param_push(*ploc);
                        lir.call_method("string", 1, *ploc).map_err(|e| AstError::from_lir(*ploc, e))?;
                        lir.stack_param_push(*ploc);
                        lir.stack_swap(*ploc);
                        lir.call_method("add", 2, *ploc).map_err(|e| AstError::from_lir(*ploc, e))?;
                    }
                    FormatArg::Var {name,loc: vloc,chain,} => {
                        lir.stack_param_push(*vloc);
                        lir.get_var(name, chain.is_empty(), *vloc);

                        if chain.is_empty() {
                            //
                            lir.block_start(None, *vloc);
                            lir.block_start(None, *vloc);

                            //
                            lir.to_block_end(JmpCond::Undefined, 0, *vloc).map_err(|e| AstError::from_lir(*vloc, e))?;
                            lir.stack_param_push(*vloc);
                            lir.call_method("string", 1, *vloc).map_err(|e| AstError::from_lir(*vloc, e))?;
                            lir.to_block_end(JmpCond::None, 1, *vloc).map_err(|e| AstError::from_lir(*vloc, e))?;

                            //
                            lir.block_end().map_err(|e| AstError::from_lir(*vloc, e))?;

                            //
                            lir.result_string("undefined", *vloc);

                            //
                            lir.block_end().map_err(|e| AstError::from_lir(*vloc, e))?;
                        } else {
                            for a in chain {
                                match a {
                                    FormatAccess::Field(field_type, floc) => {
                                        lir.stack_param_push(*floc);

                                        match field_type {
                                            FormatFieldType::Index(x) => lir.result_int(*x),
                                            FormatFieldType::Name(x) => lir.result_string(x, *floc),
                                        }

                                        lir.stack_param_push(*floc);
                                        lir.stack_swap(*floc);
                                        lir.call_method("_field", 2, *floc).map_err(|e| AstError::from_lir(*floc, e))?;
                                    }
                                    FormatAccess::Index(x, iloc) => {
                                        lir.stack_param_push(*iloc);
                                        lir.result_int(*x);
                                        lir.stack_param_push(*iloc);
                                        lir.stack_swap(*iloc);
                                        lir.call_method("_index", 2, *iloc).map_err(|e| AstError::from_lir(*iloc, e))?;
                                    }
                                }
                            }

                            lir.stack_param_push(*vloc);
                            lir.call_method("string", 1, *vloc).map_err(|e| AstError::from_lir(*vloc, e))?;
                        }

                        lir.stack_param_push(*vloc);
                        lir.stack_swap(*vloc);
                        lir.call_method("add", 2, *vloc).map_err(|e| AstError::from_lir(*vloc, e))?;
                    }
                }
            }

            for (i, arg) in extra_args.iter().enumerate() {
                if *has_prefix || i > 0 {
                    lir.stack_param_push(*loc);
                    lir.result_string(" ", *loc);
                    lir.stack_param_push(*loc);
                    lir.stack_swap(*loc);
                    lir.call_method("add", 2, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
                }

                lir.stack_param_push(*loc);

                lower_expr(arg, lir, ctx)?;

                lir.stack_param_push(*loc);
                lir.call_method("string", 1, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
                lir.stack_param_push(*loc);
                lir.stack_swap(*loc);
                lir.call_method("add", 2, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            }
        }
        AstExpr::Print { expr, newline, loc } => {
            lower_expr(expr, lir, ctx)?;

            lir.stack_param_push(*loc);
            lir.call_method("stdout", 1, *loc).map_err(|e| AstError::from_lir(*loc, e))?;

            if *newline {
                lir.result_string("\n", *loc);
                lir.stack_param_push(*loc);
                lir.call_method("stdout", 1, *loc).map_err(|e| AstError::from_lir(*loc, e))?;
            }
        }
    }

    Ok(())
}
