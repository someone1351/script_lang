use crate::lir::AnonIdGen;
use crate::build::{JmpCond, Loc};
use crate::compiler::lir::Ast;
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

pub fn lower_to_ast<'a>(exprs: &[HirExpr<'a>], ast: &mut Ast<'a>) -> Result<(), HirError> {
    let mut ctx = LowerCtx::new();
    lower_seq(exprs, ast, &mut ctx)?;
    Ok(())
}

fn lower_seq<'a>(exprs: &[HirExpr<'a>], ast: &mut Ast<'a>, ctx: &mut LowerCtx,) -> Result<(), HirError> {
    if exprs.is_empty() {
        ast.result_void();
        return Ok(());
    }

    for expr in exprs {
        lower_expr(expr, ast, ctx)?;
    }

    Ok(())
}

fn lower_step<'a>(step: &AccessStep<'a>, ast: &mut Ast<'a>, ctx: &mut LowerCtx,) -> Result<(), HirError> {
    match step {
        AccessStep::FieldName(name, loc) => {
            ast.stack_param_push(*loc);
            ast.result_string(name, *loc);
            ast.stack_param_push(*loc);
            ast.stack_swap(*loc);
            ast.call_method("_field", 2, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
        }
        AccessStep::FieldIndex(idx, loc) => {
            ast.stack_param_push(*loc);
            ast.result_int(*idx);
            ast.stack_param_push(*loc);
            ast.stack_swap(*loc);
            ast.call_method("_field", 2, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
        }
        AccessStep::Index(idx_expr, loc) => {
            ast.stack_param_push(*loc);

            lower_expr(idx_expr, ast, ctx)?;

            ast.stack_param_push(*loc);
            ast.stack_swap(*loc);
            ast.call_method("_index", 2, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
        }
        AccessStep::Call(args, loc) => {
            let self_var = ctx.anon_gen.next_id();

            //
            ast.block_start(None, *loc);

            //
            ast.decl_anon_var(self_var, *loc);

            for arg in args.iter().rev() {
                lower_expr(arg, ast, ctx)?;
                ast.stack_param_push(*loc);
            }

            ast.get_anon_var(self_var, *loc);
            ast.call_result(args.len(), None, *loc).map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        AccessStep::CallField(field_name, args, loc) => {
            let self_var = ctx.anon_gen.next_id();

            //
            ast.block_start(None, *loc);

            //
            ast.decl_anon_var(self_var, *loc);

            //
            ast.block_start(None, *loc);

            //
            for arg in args.iter().rev() {
                lower_expr(arg, ast, ctx)?;
                ast.stack_param_push(*loc);
            }

            ast.get_anon_var(self_var, *loc);
            ast.stack_param_push(*loc);
            ast.try_call_method(field_name, args.len() + 1, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            ast.to_block_end(JmpCond::NotUndefined, 0, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            ast.result_string(field_name, *loc);
            ast.stack_param_push(*loc);
            ast.stack_swap(*loc);
            ast.call_method("_field", 2, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            ast.call_result(args.len(), Some(field_name), *loc).map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
    }
    Ok(())
}

fn lower_step_key<'a>(step: &AccessStep<'a>, ast: &mut Ast<'a>, ctx: &mut LowerCtx,) -> Result<(Loc, bool), HirError> {
    match step {
        AccessStep::FieldName(name, loc) => {
            ast.result_string(name, *loc);
            Ok((*loc, true))
        }
        AccessStep::FieldIndex(idx, loc) => {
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
fn lower_expr<'a>(expr: &HirExpr<'a>, ast: &mut Ast<'a>, ctx: &mut LowerCtx,) -> Result<(), HirError> {
    match expr {
        HirExpr::Nil(_) => {
            ast.result_nil();
        }
        HirExpr::Void(_) => {
            ast.result_void();
        }
        HirExpr::Bool(v, _) => {
            ast.result_bool(*v);
        }
        HirExpr::Int(v, _) => {
            ast.result_int(*v);
        }
        HirExpr::Float(v, _) => {
            ast.result_float(*v);
        }
        HirExpr::String(v, loc) => {
            ast.result_string(v, *loc);
        }
        HirExpr::Var(name, loc) => {
            ast.get_var(name, false, *loc);
        }
        HirExpr::Include(path, loc) => {
            ast.include(path, *loc);
        }
        HirExpr::Unary { op, expr, loc } => {
            lower_expr(expr, ast, ctx)?;

            ast.stack_param_push(*loc);
            ast.call_method(op, 1, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::Binary { op, lhs, rhs, loc } => {
            lower_expr(lhs, ast, ctx)?;

            ast.stack_param_push(*loc);

            lower_expr(rhs, ast, ctx)?;

            ast.stack_param_push(*loc);
            ast.stack_swap(*loc);
            ast.call_method(op, 2, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::ShortCircuit { is_or, terms, loc } => {
            let cond = if *is_or {JmpCond::True} else {JmpCond::False};

            //
            ast.block_start(None, *loc);

            //
            if let Some((last, init)) = terms.split_last() {
                for term in init {
                    lower_expr(term, ast, ctx)?;
                    ast.to_block_end(cond, 0, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
                }

                lower_expr(last, ast, ctx)?;
            }

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::GetChain { base, chain } => {
            lower_expr(base, ast, ctx)?;

            for step in chain {
                lower_step(step, ast, ctx)?;
            }
        }
        HirExpr::SetChain {base,chain,compound_op,rhs,op_loc,} => {
            let Some((target_step, prefix_steps)) = chain.split_last() else {
                return Err(HirError::new(*op_loc, HirErrorType::InvalidSetTarget));
            };

            let last_call_chain_ind = prefix_steps.iter().rposition(|s| {
                matches!(s, AccessStep::Call(_, _) | AccessStep::CallField(_, _, _))
            });

            let wb_start = last_call_chain_ind.map(|i| i + 1).unwrap_or(0);

            //self
            lower_expr(base, ast, ctx)?;

            //gets/calls up to last call
            for step in &prefix_steps[..wb_start] {
                lower_step(step, ast, ctx)?;
            }

            // Evaluate intermediate steps while keeping parent container & key on the param stack for writeback
            for step in &prefix_steps[wb_start..] {
                let (step_loc, is_field) = match step {
                    AccessStep::FieldName(_, l) | AccessStep::FieldIndex(_, l) => (*l, true),
                    AccessStep::Index(_, l) => (*l, false),
                    _ => unreachable!(),
                };

                let func = if is_field { "_field" } else { "_index" };

                ast.stack_param_push(step_loc); //container (for writeback)
                ast.stack_param_push(step_loc); //container (for get)

                lower_step_key(step, ast, ctx)?; //key

                ast.stack_param_push(step_loc); //key (for writeback)
                ast.stack_param_push(step_loc); //key (for get)
                ast.stack_rot_left(step_loc);

                //(container, key)
                ast.call_method(func, 2, step_loc).map_err(|e| HirError::from_ast(step_loc, e))?; //get, result = next container
            }

            // Evaluate final target key, optional compound op, and RHS
            ast.stack_param_push(*op_loc); // target container (for set)

            if compound_op.is_some() {
                ast.stack_param_push(*op_loc); // target container dup (for get)
            }

            let (target_loc, is_field) = lower_step_key(target_step, ast, ctx)?; //target key
            let end_field_func = if is_field { "_field" } else { "_index" };

            ast.stack_param_push(target_loc); //target key (for set)

            if compound_op.is_some() {
                ast.stack_param_push(target_loc); //target key (for get)
                ast.stack_rot_left(target_loc);

                //(target_container, target_key)
                ast.call_method(end_field_func, 2, target_loc).map_err(|e| HirError::from_ast(target_loc, e))?; //result = cur_val
                ast.stack_param_push(target_loc); //cur_val (for compound op)
            }

            lower_expr(rhs, ast, ctx)?; //eval rhs

            if let Some(op_method) = compound_op {
                ast.stack_param_push(*op_loc); //rhs (for compound op)
                ast.stack_swap(*op_loc);

                //(current_value, rhs_value)
                ast.call_method(op_method, 2, *op_loc).map_err(|e| HirError::from_ast(*op_loc, e))?; //op(cur_val,rhs)
            }

            ast.stack_param_push(target_loc); //cur_val or op(cur_val,rhs)
            ast.stack_swap(target_loc);
            ast.stack_rot_left(target_loc);

            //(target_container, target_key, new_value)
            ast.call_method(end_field_func, 3, target_loc).map_err(|e| HirError::from_ast(target_loc, e))?; //set target container, returnss void (stop) or updated target container

            // Write back modified copies up the chain; stop early if a setter mutates in-place (returns Void)
            let wb_end_label = ctx.anon_gen.next_id();

            for step in prefix_steps[wb_start..].iter().rev() {
                let (field_loc, is_field) = match step {
                    AccessStep::FieldName(_, l) | AccessStep::FieldIndex(_, l) => (*l, true),
                    AccessStep::Index(_, l) => (*l, false),
                    _ => unreachable!(),
                };

                let func = if is_field { "_field" } else { "_index" };

                ast.anon_goto(JmpCond::Void, wb_end_label, field_loc);
                ast.stack_param_push(field_loc); //updated target container
                ast.stack_swap(field_loc);
                ast.stack_rot_left(field_loc);

                //(parent_container, step_key, updated_child_container)
                ast.call_method(func, 3, field_loc).map_err(|e| HirError::from_ast(field_loc, e))?; //result = updated_container or void(stop)
            }

            if last_call_chain_ind.is_none() {
                if let HirExpr::Var(root_name, root_loc) = base.as_ref() {
                    ast.anon_goto(JmpCond::Void, wb_end_label, *root_loc);
                    ast.set_var_ext(root_name, true, true, *root_loc); //set root
                }
            }

            ast.anon_label(wb_end_label, *op_loc);
        }
        HirExpr::VarDecl { name, init, loc } => {
            let mut no_writeback = false;

            if let Some(init_expr) = init {
                no_writeback = matches!(init_expr.as_ref(), HirExpr::Array(_, _) | HirExpr::Dict(_, _) );
                lower_expr(init_expr, ast, ctx)?;
            } else {
                ast.result_nil();
            }

            ast.decl_var_start_ext(name, no_writeback);
            ast.decl_var_end(*loc).map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::SetVar {name,compound_op,rhs,name_loc,op_loc,} => {
            lower_expr(rhs, ast, ctx)?;

            if let Some(func) = compound_op {
                ast.stack_param_push(*op_loc);
                ast.get_var(name, false, *name_loc);
                ast.stack_param_push(*name_loc);
                ast.call_method(func, 2, *op_loc).map_err(|e| HirError::from_ast(*op_loc, e))?;
            }

            ast.set_var(name, *name_loc);
        }
        HirExpr::Block(stmts, loc) => {
            //
            ast.block_start(None, *loc);

            //
            lower_seq(stmts, ast, ctx)?;

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::IfChain {branches,else_body,loc,} => {
            //
            ast.block_start(None, *loc);

            //
            for (cond, body) in branches {
                //
                ast.block_start(None, *loc);

                //
                lower_expr(cond, ast, ctx)?;

                ast.to_block_end(JmpCond::False, 0, *loc).map_err(|e| HirError::from_ast(*loc, e))?;

                lower_seq(body, ast, ctx)?;

                ast.to_block_end(JmpCond::None, 1, *loc).map_err(|e| HirError::from_ast(*loc, e))?;

                //
                ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
            }

            if let Some(else_stmts) = else_body {
                lower_seq(else_stmts, ast, ctx)?;
            } else {
                ast.result_void();
            }

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::While { cond, body, loc } => {
            let r_val = ctx.anon_gen.next_id();

            //
            ast.block_start(None, *loc);

            //
            ast.result_void();
            ast.decl_anon_var(r_val, *loc);

            //
            ast.block_start(Some("loop"), *loc);

            ctx.in_loop_cond_depth += 1;

            let cond_res = lower_expr(cond, ast, ctx);

            ctx.in_loop_cond_depth -= 1;
            cond_res?;

            ast.stack_param_push(*loc);
            ast.call_method("not", 1, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            ast.to_block_end(JmpCond::True, 0, *loc).map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.block_start(Some("continue"), *loc);

            //
            ast.result_void();

            lower_seq(body, ast, ctx)?;

            ast.set_anon_var(r_val, *loc);

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.to_block_start(JmpCond::None, 0, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
            ast.get_anon_var(r_val, *loc);

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }

        HirExpr::Loop { body, loc } => {
            let r_val = ctx.anon_gen.next_id();

            //
            ast.block_start(None, *loc);

            //
            ast.result_void();
            ast.decl_anon_var(r_val, *loc);

            //
            ast.block_start(Some("loop"), *loc);
            ast.block_start(Some("continue"), *loc);

            //
            ast.result_void();

            lower_seq(body, ast, ctx)?;

            ast.set_anon_var(r_val, *loc);

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.to_block_start(JmpCond::None, 0, *loc).map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.get_anon_var(r_val, *loc);

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }

        HirExpr::ForRange {var,from,to,inclusive,body,loc,} => {
            let r_val = ctx.anon_gen.next_id();
            let n_val = ctx.anon_gen.next_id();
            let cmp_func = if *inclusive { "le" } else { "lt" };

            //
            ast.block_start(None, *loc);

            //
            ast.decl_var_start(var);

            lower_expr(to, ast, ctx)?;

            ast.decl_anon_var(n_val, *loc);
            ast.result_void();
            ast.decl_anon_var(r_val, *loc);

            lower_expr(from, ast, ctx)?;

            ast.decl_var_end(*loc).map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.block_start(Some("loop"), *loc);
            ast.block_start(Some("continue"), *loc);

            //
            ast.get_anon_var(n_val, *loc);
            ast.stack_param_push(*loc);
            ast.get_var(var, false, *loc);
            ast.stack_param_push(*loc);
            ast.call_method(cmp_func, 2, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            ast.to_block_end(JmpCond::False, 1, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            ast.result_void();

            lower_seq(body, ast, ctx)?;

            ast.set_anon_var(r_val, *loc);

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.result_int(1);
            ast.stack_param_push(*loc);
            ast.get_var(var, false, *loc);
            ast.stack_param_push(*loc);
            ast.call_method("add", 2, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            ast.set_var(var, *loc);
            ast.to_block_start(JmpCond::None, 0, *loc).map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.get_anon_var(r_val, *loc);

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::Break(loc) => {
            let skip = usize::from(ctx.in_loop_cond_depth > 0);
            let found = ast.to_label_block_end(JmpCond::None, "loop", skip, *loc).map_err(|e| HirError::from_ast(*loc, e))?;

            if !found {
                return Err(HirError::new(*loc, HirErrorType::BreakNotInLoop));
            }
        }
        HirExpr::Continue(loc) => {
            let found = ast.to_label_block_end(JmpCond::None, "continue", 0, *loc).map_err(|e| HirError::from_ast(*loc, e))?;

            if !found {
                return Err(HirError::new(*loc, HirErrorType::ContinueNotInLoop));
            }
        }
        HirExpr::Return(val, loc) => {
            if let Some(v) = val {
                lower_expr(v, ast, ctx)?;
            } else {
                ast.result_void();
            }

            let found = ast.to_label_block_end(JmpCond::None, "func", 0, *loc).map_err(|e| HirError::from_ast(*loc, e))?;

            if !found {
                return Err(HirError::new(*loc, HirErrorType::ReturnNotInFunc));
            }
        }
        HirExpr::Label(name, loc) => {
            ast.label(name, *loc);
        }
        HirExpr::Goto(name, loc) => {
            ast.goto(JmpCond::None, name, *loc);
        }
        HirExpr::Func {name,params,variadic,body,loc,} => {
            ast.func_start(params.clone(), *variadic, *name, *loc).map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.block_start(Some("func"), *loc);

            //
            lower_seq(body, ast, ctx)?;

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.func_end().map_err(|e| HirError::from_ast(*loc, e))?;

            if let Some(fn_name) = name {
                ast.decl_var_start(fn_name);
                ast.decl_var_end(*loc).map_err(|e| HirError::from_ast(*loc, e))?;
            }
        }
        HirExpr::CallFunc { name, args, loc } => {
            for arg in args.iter().rev() {
                lower_expr(arg, ast, ctx)?;
                ast.stack_param_push(*loc);
            }

            ast.call_var_or_method(name, args.len(), *loc).map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::CallVal { callee, args, loc } => {
            let self_var = ctx.anon_gen.next_id();

            lower_expr(callee, ast, ctx)?;

            //
            ast.block_start(None, *loc);

            //
            ast.decl_anon_var(self_var, *loc);

            for arg in args.iter().rev() {
                lower_expr(arg, ast, ctx)?;
                ast.stack_param_push(*loc);
            }

            ast.get_anon_var(self_var, *loc);
            ast.call_result(args.len(), None, *loc).map_err(|e| HirError::from_ast(*loc, e))?;

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::Array(elems, loc) => {
            let d_var = ctx.anon_gen.next_id();

            //
            ast.block_start(None, *loc);

            //
            ast.call_method("array", 0, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            ast.decl_anon_var(d_var, *loc);

            for elem in elems {
                lower_expr(elem, ast, ctx)?;

                ast.stack_param_push(*loc);
                ast.get_anon_var(d_var, *loc);
                ast.stack_param_push(*loc);
                ast.call_method("push", 2, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            }

            ast.get_anon_var(d_var, *loc);

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::Dict(entries, loc) => {
            let d_var = ctx.anon_gen.next_id();

            //
            ast.block_start(None, *loc);

            //
            ast.call_method("dict", 0, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            ast.decl_anon_var(d_var, *loc);

            for (key, val) in entries {
                lower_expr(val, ast, ctx)?;

                ast.stack_param_push(*loc);

                lower_expr(key, ast, ctx)?;

                ast.stack_param_push(*loc);
                ast.get_anon_var(d_var, *loc);
                ast.stack_param_push(*loc);
                ast.call_method("insert", 3, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            }

            ast.get_anon_var(d_var, *loc);

            //
            ast.block_end().map_err(|e| HirError::from_ast(*loc, e))?;
        }
        HirExpr::Format {has_prefix,items,extra_args,loc,} => {
            ast.result_string("", *loc);

            for item in items {
                match item {
                    FormatArg::Text(t) => {
                        ast.stack_param_push(*loc);
                        ast.result_string(t, *loc);
                        ast.stack_param_push(*loc);
                        ast.stack_swap(*loc);
                        ast.call_method("add", 2, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
                    }
                    FormatArg::Positional { expr, loc: ploc } => {
                        ast.stack_param_push(*ploc);

                        lower_expr(expr, ast, ctx)?;

                        ast.stack_param_push(*ploc);
                        ast.call_method("string", 1, *ploc).map_err(|e| HirError::from_ast(*ploc, e))?;
                        ast.stack_param_push(*ploc);
                        ast.stack_swap(*ploc);
                        ast.call_method("add", 2, *ploc).map_err(|e| HirError::from_ast(*ploc, e))?;
                    }
                    FormatArg::Var {name,loc: vloc,chain,} => {
                        ast.stack_param_push(*vloc);
                        ast.get_var(name, chain.is_empty(), *vloc);

                        if chain.is_empty() {
                            //
                            ast.block_start(None, *vloc);
                            ast.block_start(None, *vloc);

                            //
                            ast.to_block_end(JmpCond::Undefined, 0, *vloc).map_err(|e| HirError::from_ast(*vloc, e))?;
                            ast.stack_param_push(*vloc);
                            ast.call_method("string", 1, *vloc).map_err(|e| HirError::from_ast(*vloc, e))?;
                            ast.to_block_end(JmpCond::None, 1, *vloc).map_err(|e| HirError::from_ast(*vloc, e))?;

                            //
                            ast.block_end().map_err(|e| HirError::from_ast(*vloc, e))?;

                            //
                            ast.result_string("undefined", *vloc);

                            //
                            ast.block_end().map_err(|e| HirError::from_ast(*vloc, e))?;
                        } else {
                            for a in chain {
                                match a {
                                    FormatAccess::Field(field_type, floc) => {
                                        ast.stack_param_push(*floc);

                                        match field_type {
                                            FormatFieldType::Index(x) => ast.result_int(*x),
                                            FormatFieldType::Name(x) => ast.result_string(x, *floc),
                                        }

                                        ast.stack_param_push(*floc);
                                        ast.stack_swap(*floc);
                                        ast.call_method("_field", 2, *floc).map_err(|e| HirError::from_ast(*floc, e))?;
                                    }
                                    FormatAccess::Index(x, iloc) => {
                                        ast.stack_param_push(*iloc);
                                        ast.result_int(*x);
                                        ast.stack_param_push(*iloc);
                                        ast.stack_swap(*iloc);
                                        ast.call_method("_index", 2, *iloc).map_err(|e| HirError::from_ast(*iloc, e))?;
                                    }
                                }
                            }

                            ast.stack_param_push(*vloc);
                            ast.call_method("string", 1, *vloc).map_err(|e| HirError::from_ast(*vloc, e))?;
                        }

                        ast.stack_param_push(*vloc);
                        ast.stack_swap(*vloc);
                        ast.call_method("add", 2, *vloc).map_err(|e| HirError::from_ast(*vloc, e))?;
                    }
                }
            }

            for (i, arg) in extra_args.iter().enumerate() {
                if *has_prefix || i > 0 {
                    ast.stack_param_push(*loc);
                    ast.result_string(" ", *loc);
                    ast.stack_param_push(*loc);
                    ast.stack_swap(*loc);
                    ast.call_method("add", 2, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
                }

                ast.stack_param_push(*loc);

                lower_expr(arg, ast, ctx)?;

                ast.stack_param_push(*loc);
                ast.call_method("string", 1, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
                ast.stack_param_push(*loc);
                ast.stack_swap(*loc);
                ast.call_method("add", 2, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            }
        }
        HirExpr::Print { expr, newline, loc } => {
            lower_expr(expr, ast, ctx)?;

            ast.stack_param_push(*loc);
            ast.call_method("stdout", 1, *loc).map_err(|e| HirError::from_ast(*loc, e))?;

            if *newline {
                ast.result_string("\n", *loc);
                ast.stack_param_push(*loc);
                ast.call_method("stdout", 1, *loc).map_err(|e| HirError::from_ast(*loc, e))?;
            }
        }
    }

    Ok(())
}
