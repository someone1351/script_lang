use crate::build::{JmpCond, Loc};
use crate::compiler::builder::{Builder, BuilderError};
use super::parser::Expr;

#[derive(Clone)]
pub(super) enum Node<'a> {
    Eval(&'a Expr<'a>),
}

pub(super) type MiniBuilder<'a> = Builder<'a, Node<'a>, String>;
type BuildRes = Result<(), BuilderError<String>>;

fn b_err(loc: Loc, msg: impl Into<String>) -> BuilderError<String> {
    BuilderError::new(loc, msg.into())
}

pub(super) fn compile_expr<'a>(b: &mut MiniBuilder<'a>, expr: &'a Expr<'a>) -> BuildRes {
    let loc = expr.loc();
    match expr {
        Expr::Int(v, _) => {
            b.result_int(*v);
        }
        Expr::Float(v, _) => {
            b.result_float(*v);
        }
        Expr::Str(s, _) => {
            b.result_string(s.as_str(), loc);
        }
        Expr::Var(name, _) => match *name {
            "true" => {
                b.result_bool(true);
            }
            "false" => {
                b.result_bool(false);
            }
            "nil" => {
                b.result_nil();
            }
            "void" => {
                b.result_void();
            }
            v => {
                b.get_var(v, loc);
            }
        },
        Expr::Decl(decls, _) => {
            for (name, init, loc) in decls {
                b.decl_var_start(name);
                if let Some(val) = init {
                    b.eval(Node::Eval(val));
                } else {
                    b.result_nil();
                }
                b.decl_var_end(*loc);
            }
        }
        Expr::Assign(name, val, loc) => {
            b.eval(Node::Eval(val)).set_var(name, *loc);
        }
        Expr::Block(stmts, loc) => {
            b.block_start(None, *loc);
            if stmts.is_empty() {
                b.result_void();
            } else {
                for s in stmts {
                    compile_expr(b, s)?;
                }
            }
            b.block_end(*loc);
        }
        Expr::If {
            cond,
            then_b,
            else_b,
            loc,
        } => {
            b.block_start(None, *loc);
            if let Some(eb) = else_b {
                b.block_start(None, eb.loc())
                    .eval(Node::Eval(cond))
                    .to_block_end(JmpCond::False, 0, cond.loc())
                    .eval(Node::Eval(then_b))
                    .to_block_end(JmpCond::None, 1, then_b.loc())
                    .block_end(eb.loc())
                    .eval(Node::Eval(eb));
            } else {
                b.eval(Node::Eval(cond))
                    .to_block_end(JmpCond::False, 0, cond.loc())
                    .eval(Node::Eval(then_b));
            }
            b.block_end(*loc);
        }
        Expr::While { cond, body, loc } => {
            b.block_start(Some("loop"), *loc)
                .eval_with_flags(Node::Eval(cond), [("in_loop_cond", 1)])
                .to_block_end(JmpCond::False, 0, cond.loc())
                .eval(Node::Eval(body))
                .to_block_start(JmpCond::None, 0, body.loc())
                .block_end(*loc);
        }
        Expr::Break(loc) => {
            let skip = usize::from(b.get_flag("in_loop_cond").is_some());
            b.to_block_end_label(
                JmpCond::None,
                "loop",
                skip,
                Some(b_err(*loc, "break outside loop")),
                *loc,
            );
        }
        Expr::Continue(loc) => {
            let skip = usize::from(b.get_flag("in_loop_cond").is_some());
            b.to_block_start_label(
                JmpCond::None,
                "loop",
                skip,
                Some(b_err(*loc, "continue outside loop")),
                *loc,
            );
        }
        Expr::Return(val, loc) => {
            if let Some(v) = val {
                b.eval(Node::Eval(v));
            } else {
                b.result_void();
            }
            b.to_block_end_label(
                JmpCond::None,
                "func",
                0,
                Some(b_err(*loc, "return outside function")),
                *loc,
            );
        }
        Expr::Fn {
            name,
            params,
            body,
            loc,
        } => {
            let (mut names, mut variadic) = (Vec::new(), false);
            for p in params {
                if variadic {
                    return Err(b_err(p.loc(), "variadic parameter must be last"));
                }
                let Expr::Var(sym, ploc) = p else {
                    return Err(b_err(p.loc(), "expected parameter name"));
                };
                if let Some(n) = sym.strip_suffix("...") {
                    if n.is_empty() {
                        return Err(b_err(*ploc, "expected parameter name before '...'"));
                    }
                    names.push(n);
                    variadic = true;
                } else {
                    names.push(*sym);
                }
            }
            if let Some(n) = name {
                b.decl_var_start(n).result_nil().decl_var_end(*loc);
            }
            b.func_start(names, variadic, *name, *loc)
                .block_start(Some("func"), *loc)
                .eval(Node::Eval(body))
                .block_end(*loc)
                .func_end(*loc);
            if let Some(n) = name {
                b.set_var(n, *loc);
            }
        }
        Expr::CallExpr { callee, args, loc } => {
            b.block_start(None, *loc)
                .decl_var_start("$fn")
                .eval(Node::Eval(callee))
                .decl_var_end(callee.loc());
            for arg in args.iter().rev() {
                b.eval(Node::Eval(arg)).param_push(arg.loc());
            }
            b.get_var("$fn", *loc)
                .call_result(args.len(), None, *loc)
                .block_end(*loc);
        }
        Expr::Call { name, args, loc } => match *name {
            "include" => {
                let [Expr::Str(p, ploc)] = args.as_slice() else {
                    return Err(b_err(*loc, "usage: include(\"path\")"));
                };
                b.include(p.as_str(), *ploc);
            }
            "and" | "or" => {
                if args.len() < 2 {
                    return Err(b_err(*loc, "and/or requires at least 2 arguments"));
                }
                let cond = if *name == "or" {
                    JmpCond::True
                } else {
                    JmpCond::False
                };
                b.block_start(None, *loc);
                for arg in args {
                    b.eval(Node::Eval(arg)).to_block_end(cond, 0, arg.loc());
                }
                b.block_end(*loc);
            }
            "print" | "println" => {
                for arg in args.iter() {
                    let aloc = arg.loc();
                    b.eval(Node::Eval(arg))
                        .param_push(aloc)
                        .call_method("string", 1, aloc)
                        .param_push(aloc)
                        .call_method("stdout", 1, aloc);
                }
                if *name == "println" {
                    b.result_string("\n", *loc)
                        .param_push(*loc)
                        .call_method("stdout", 1, *loc);
                }
            }
            _ if args.is_empty() => {
                b.get_var_or_call_method(name, *loc);
            }
            _ => {
                for arg in args.iter().rev() {
                    b.eval(Node::Eval(arg)).param_push(arg.loc());
                }
                b.call(name, args.len(), *loc);
            }
        },
    }
    Ok(())
}
