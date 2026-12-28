use std::borrow::Cow;
use super::{HirAccessStep, HirExpr};

pub fn fold_constants<'a>(exprs: &mut Vec<HirExpr<'a>>) {
    for expr in exprs.iter_mut() {
        fold_expr(expr);
    }
}

fn contains_label(exprs: &[HirExpr<'_>]) -> bool {
    exprs.iter().any(|e| match e {
        HirExpr::Label(_, _, _) => true,
        HirExpr::Block(stmts, _) | HirExpr::Func { body: stmts, .. } => {
            contains_label(stmts)
        }
        HirExpr::Loop { body, step, .. } => {
            contains_label(body) || step.as_ref().is_some_and(|s| contains_label(s))
        }
        HirExpr::IfChain { branches, else_body, .. } => {
            branches.iter().any(|(_, b)| contains_label(b))
                || else_body.as_ref().is_some_and(|b| contains_label(b))
        }
        _ => false,
    })
}

fn fold_step<'a>(step: &mut HirAccessStep<'a>) {
    match step {
        HirAccessStep::FieldName(_, _) | HirAccessStep::FieldIndex(_, _) => {}
        HirAccessStep::Index(expr, _) => fold_expr(expr),
        HirAccessStep::Call(args, _) | HirAccessStep::CallField(_, args, _) => fold_constants(args),
    }
}

fn fold_expr<'a>(expr: &mut HirExpr<'a>) {
    match expr {
        HirExpr::Nil(_)
        | HirExpr::Void(_)
        | HirExpr::Bool(_, _)
        | HirExpr::Int(_, _)
        | HirExpr::Float(_, _)
        | HirExpr::String(_, _)
        | HirExpr::Include(_, _)
        | HirExpr::LocalVar{..}
        | HirExpr::GlobalConst{..}
        | HirExpr::Break(_)
        | HirExpr::Continue(_)
        | HirExpr::Label(_, _, _)
        | HirExpr::Goto(_, _) => {}

        HirExpr::VarDecl { init: Some(init), .. } => fold_expr(init),
        HirExpr::VarDecl { init: None, .. } => {}
        HirExpr::SetLocal { rhs, .. } => fold_expr(rhs),
        HirExpr::Return(Some(val), _) => fold_expr(val),
        HirExpr::Return(None, _) => {}

        HirExpr::Array(elems, _) => fold_constants(elems),
        HirExpr::Dict(entries, _) => {
            for (k, v) in entries {
                fold_expr(k);
                fold_expr(v);
            }
        }

        HirExpr::GetChain { base, chain } => {
            fold_expr(base);
            for step in chain {
                fold_step(step);
            }
        }

        HirExpr::SetChain { base, chain, rhs, .. } => {
            fold_expr(base);
            for step in chain {
                fold_step(step);
            }
            fold_expr(rhs);
        }

        HirExpr::Block(stmts, _) | HirExpr::Func { body: stmts, .. } => {
            fold_constants(stmts);
        }
        HirExpr::Loop { body, step, .. } => {
            fold_constants(body);

            if let Some(step_stmts) = step {
                fold_constants(step_stmts);
            }
        }
        HirExpr::Unary { op, expr: inner, loc } => {
            fold_expr(inner);
            let loc = *loc;
            let folded = match (*op, inner.as_ref()) {
                ("not", HirExpr::Bool(b, _)) => Some(HirExpr::Bool(!b, loc)),
                ("neg", HirExpr::Int(i, _)) => i.checked_neg().map(|v| HirExpr::Int(v, loc)),
                ("neg", HirExpr::Float(f, _)) => Some(HirExpr::Float(-f, loc)),
                ("abs", HirExpr::Int(i, _)) => i.checked_abs().map(|v| HirExpr::Int(v, loc)),
                ("abs", HirExpr::Float(f, _)) => Some(HirExpr::Float(f.abs(), loc)),
                _ => None,
            };
            if let Some(new_expr) = folded {
                *expr = new_expr;
            }
        }

        HirExpr::Binary { op, lhs, rhs, loc } => {
            fold_expr(lhs);
            fold_expr(rhs);
            let loc = *loc;

            // Re-associate `(x + "a") + "b"` -> `x + "ab"` from desugared string formatting
            if *op == "add" {
                if let (
                    HirExpr::Binary {
                        op: "add",
                        lhs: inner_lhs,
                        rhs: inner_rhs,
                        loc: inner_loc,
                    },
                    HirExpr::String(s2, _),
                ) = (lhs.as_mut(), rhs.as_ref())
                {
                    if let HirExpr::String(s1, _) = inner_rhs.as_mut() {
                        if s1.is_empty() {
                            *s1 = Cow::Owned(s2.to_string());
                        } else if !s2.is_empty() {
                            s1.to_mut().push_str(s2);
                        }
                        *inner_loc = loc;
                        let taken = std::mem::replace(inner_lhs.as_mut(), HirExpr::Nil(loc));
                        let taken_rhs = std::mem::replace(inner_rhs.as_mut(), HirExpr::Nil(loc));
                        *lhs = Box::new(taken);
                        *rhs = Box::new(taken_rhs);
                    }
                }
            }

            if let Some(new_expr) = eval_binary(*op, lhs, rhs, loc) {
                *expr = new_expr;
            }
        }

        HirExpr::ShortCircuit { is_or, terms, loc } => {
            fold_constants(terms);
            let short_val = *is_or; // `or` stops on true, `and` stops on false
            let mut simplified = Vec::with_capacity(terms.len());
            for term in std::mem::take(terms) {
                match term {
                    HirExpr::Bool(b, _) if b == short_val => {
                        simplified.push(HirExpr::Bool(b, *loc));
                        break;
                    }
                    HirExpr::Bool(_, _) => {
                        // Neutral element (`true` in `and`, `false` in `or`): skip
                    }
                    other => simplified.push(other),
                }
            }
            if simplified.is_empty() {
                *expr = HirExpr::Bool(!short_val, *loc);
            } else if simplified.len() == 1 {
                *expr = simplified.pop().unwrap();
            } else {
                *terms = simplified;
            }
        }

        HirExpr::CallMethod { name, args, loc, .. } => {
            fold_constants(args);
            let loc = *loc;
            if *name == "string" && args.len() == 1 {
                let folded = match &args[0] {
                    HirExpr::String(s, _) => Some(HirExpr::String(s.clone(), loc)),
                    HirExpr::Int(i, _) => Some(HirExpr::String(Cow::Owned(i.to_string()), loc)),
                    HirExpr::Float(f, _) => Some(HirExpr::String(Cow::Owned(f.to_string()), loc)),
                    HirExpr::Bool(b, _) => Some(HirExpr::String(Cow::Borrowed(if *b { "true" } else { "false" }), loc)),
                    HirExpr::Nil(_) => Some(HirExpr::String(Cow::Borrowed("nil"), loc)),
                    _ => None,
                };
                if let Some(new_expr) = folded {
                    *expr = new_expr;
                }
            }
        }

        HirExpr::CallVal { callee, args, .. } => {
            fold_expr(callee);
            fold_constants(args);
        }

        HirExpr::IfChain { branches, else_body, loc } => {
            // let mut kept_branches = Vec::with_capacity(branches.len());
            let mut folded_branches = std::mem::take(branches);
            for (cond, body) in &mut folded_branches {
                fold_expr(cond);
                fold_constants(body);
            }
            let mut resolved_else = else_body.take();

            if let Some(eb) = resolved_else.as_mut() {
                fold_constants(eb);
            }

            let mut kept_branches = Vec::with_capacity(folded_branches.len());
            let mut iter = folded_branches.into_iter();

            while let Some((cond, body)) = iter.next() {
                match cond {
                    HirExpr::Bool(false, _) if !contains_label(&body) => {}
                    HirExpr::Bool(true, _) => {
                        let remaining_has_label = iter.as_slice().iter().any(|(_, b)| contains_label(b))
                            || resolved_else.as_ref().is_some_and(|eb| contains_label(eb));
                        if !remaining_has_label {
                            resolved_else = Some(body);
                            break;
                        }
                        kept_branches.push((cond, body));
                     }
                     _ => kept_branches.push((cond, body)),
                 }
             }

            // for (mut cond, mut body) in std::mem::take(branches) {
            //     fold_expr(&mut cond);
            //     fold_constants(&mut body);
            //     match cond {
            //         HirExpr::Bool(false, _) if !contains_label(&body) => {
            //             // Dead branch without labels: drop completely
            //         }
            //         HirExpr::Bool(true, _) => {
            //             // Always taken: becomes the final `else` branch and drops subsequent branches
            //             resolved_else = Some(body);
            //             break;
            //         }
            //         _ => kept_branches.push((cond, body)),
            //     }
            // }
            // if let Some(eb) = resolved_else.as_mut() {
            //     fold_constants(eb);
            // }
            if kept_branches.is_empty() {
                match resolved_else {
                    Some(eb) => *expr = HirExpr::Block(eb, *loc),
                    None => *expr = HirExpr::Void(*loc),
                }
            } else {
                *branches = kept_branches;
                *else_body = resolved_else;
            }
        }
        HirExpr::ToString(inner, loc) => {
            fold_expr(inner);
            let loc = *loc;
            let folded = match inner.as_ref() {
                HirExpr::String(s, _) => Some(HirExpr::String(s.clone(), loc)),
                HirExpr::Int(i, _) => Some(HirExpr::String(Cow::Owned(i.to_string()), loc)),
                HirExpr::Float(f, _) => Some(HirExpr::String(Cow::Owned(f.to_string()), loc)),
                HirExpr::Bool(b, _) => Some(HirExpr::String(Cow::Borrowed(if *b { "true" } else { "false" }), loc)),
                HirExpr::Nil(_) => Some(HirExpr::String(Cow::Borrowed("nil"), loc)),
                _ => None,
            };
            if let Some(new_expr) = folded {
                *expr = new_expr;
            }
        }

    }
}

fn eval_binary<'a>(
    op: &'static str,
    lhs: &HirExpr<'a>,
    rhs: &HirExpr<'a>,
    loc: crate::Loc,
) -> Option<HirExpr<'a>> {
    match (op, lhs, rhs) {
        // String concatenation (also collapses `"" + s` and `s + ""`)
        ("add", HirExpr::String(a, _), HirExpr::String(b, _)) => {
            if a.is_empty() {
                Some(HirExpr::String(b.clone(), loc))
            } else if b.is_empty() {
                Some(HirExpr::String(a.clone(), loc))
            } else {
                let mut joined = String::with_capacity(a.len() + b.len());
                joined.push_str(a);
                joined.push_str(b);
                Some(HirExpr::String(Cow::Owned(joined), loc))
            }
        }

        ("add", HirExpr::String(a, _), HirExpr::Int(b, _)) => {
            Some(HirExpr::String(Cow::Owned(format!("{a}{b}")), loc))
        }
        ("add", HirExpr::String(a, _), HirExpr::Float(b, _)) => {
            Some(HirExpr::String(Cow::Owned(format!("{a}{b}")), loc))
        }
        ("add", HirExpr::String(a, _), HirExpr::Bool(b, _)) => {
            let s = if *b { "true" } else { "false" };
            Some(HirExpr::String(Cow::Owned(format!("{a}{s}")), loc))
        }
        ("add", HirExpr::String(a, _), HirExpr::Nil(_)) => {
            Some(HirExpr::String(Cow::Owned(format!("{a}nil")), loc))
        }

        // Integer arithmetic & comparisons (checked to preserve runtime overflow/div-by-zero errors)
        ("add", HirExpr::Int(a, _), HirExpr::Int(b, _)) => a.checked_add(*b).map(|v| HirExpr::Int(v, loc)),
        ("sub", HirExpr::Int(a, _), HirExpr::Int(b, _)) => a.checked_sub(*b).map(|v| HirExpr::Int(v, loc)),
        ("mul", HirExpr::Int(a, _), HirExpr::Int(b, _)) => a.checked_mul(*b).map(|v| HirExpr::Int(v, loc)),
        ("div", HirExpr::Int(a, _), HirExpr::Int(b, _)) if *b != 0 => a.checked_div(*b).map(|v| HirExpr::Int(v, loc)),
        ("mod", HirExpr::Int(a, _), HirExpr::Int(b, _)) if *b != 0 => a.checked_rem(*b).map(|v| HirExpr::Int(v, loc)),
        ("lt", HirExpr::Int(a, _), HirExpr::Int(b, _)) => Some(HirExpr::Bool(a < b, loc)),
        ("le", HirExpr::Int(a, _), HirExpr::Int(b, _)) => Some(HirExpr::Bool(a <= b, loc)),
        ("gt", HirExpr::Int(a, _), HirExpr::Int(b, _)) => Some(HirExpr::Bool(a > b, loc)),
        ("ge", HirExpr::Int(a, _), HirExpr::Int(b, _)) => Some(HirExpr::Bool(a >= b, loc)),
        ("eq", HirExpr::Int(a, _), HirExpr::Int(b, _)) => Some(HirExpr::Bool(a == b, loc)),
        ("ne", HirExpr::Int(a, _), HirExpr::Int(b, _)) => Some(HirExpr::Bool(a != b, loc)),

        // Float arithmetic & comparisons
        ("add", HirExpr::Float(a, _), HirExpr::Float(b, _)) => Some(HirExpr::Float(a + b, loc)),
        ("sub", HirExpr::Float(a, _), HirExpr::Float(b, _)) => Some(HirExpr::Float(a - b, loc)),
        ("mul", HirExpr::Float(a, _), HirExpr::Float(b, _)) => Some(HirExpr::Float(a * b, loc)),
        ("div", HirExpr::Float(a, _), HirExpr::Float(b, _)) if *b != 0.0 => {
            Some(HirExpr::Float(a / b, loc))
        }
        ("lt", HirExpr::Float(a, _), HirExpr::Float(b, _)) => Some(HirExpr::Bool(a < b, loc)),
        ("le", HirExpr::Float(a, _), HirExpr::Float(b, _)) => Some(HirExpr::Bool(a <= b, loc)),
        ("gt", HirExpr::Float(a, _), HirExpr::Float(b, _)) => Some(HirExpr::Bool(a > b, loc)),
        ("ge", HirExpr::Float(a, _), HirExpr::Float(b, _)) => Some(HirExpr::Bool(a >= b, loc)),
        ("eq", HirExpr::Float(a, _), HirExpr::Float(b, _)) => Some(HirExpr::Bool(a == b, loc)),
        ("ne", HirExpr::Float(a, _), HirExpr::Float(b, _)) => Some(HirExpr::Bool(a != b, loc)),
        // Bool & String equality
        ("eq", HirExpr::Bool(a, _), HirExpr::Bool(b, _)) => Some(HirExpr::Bool(a == b, loc)),
        ("ne", HirExpr::Bool(a, _), HirExpr::Bool(b, _)) => Some(HirExpr::Bool(a != b, loc)),
        ("eq", HirExpr::String(a, _), HirExpr::String(b, _)) => Some(HirExpr::Bool(a == b, loc)),
        ("ne", HirExpr::String(a, _), HirExpr::String(b, _)) => Some(HirExpr::Bool(a != b, loc)),
        _ => None,
    }
}
