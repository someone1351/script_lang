use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use crate::compiler::ast::{
    AccessStep, AstExpr, FormatAccess, FormatAlign, FormatArg, FormatFieldType, FormatPrecision,
    FormatSign, FormatSpec, FormatType,
};
use crate::build::{JmpCond, Loc};

use crate::compiler::lir::error::LirError;
use crate::compiler::lir::{Lir, LirAccessVar};


mod error;
mod node;
mod fold;
mod resolve;

pub use error::*;
pub use node::*;
pub use fold::*;
pub use resolve::*;

struct AstToHirCtx<'a> {
    next_var_id: usize,
    next_label_id: usize,
    scopes: Vec<HashMap<&'a str, VarId>>,
    label_scopes: Vec<HashMap<&'a str, LabelId>>,
    loop_depth: usize,
    in_loop_cond_depth: usize,
    func_depth: usize,
}

impl<'a> AstToHirCtx<'a> {
    fn new() -> Self {
        Self {
            next_var_id: 0,
            next_label_id: 0,
            scopes: vec![HashMap::new()],
            label_scopes: vec![HashMap::new()],
            loop_depth: 0,
            in_loop_cond_depth: 0,
            func_depth: 0,
        }
    }

    fn alloc_var(&mut self) -> VarId {
        let id = VarId(self.next_var_id);
        self.next_var_id += 1;
        id
    }

    fn alloc_label(&mut self) -> LabelId {
        let id = LabelId(self.next_label_id);
        self.next_label_id += 1;
        id
    }

    fn lookup_var(&self, name: &str) -> Option<VarId> {
        self.scopes.iter().rev().find_map(|s| s.get(name).copied())
    }

    fn insert_var(&mut self, name: &'a str) -> VarId {
        let id = self.alloc_var();
        self.scopes.last_mut().unwrap().insert(name, id);
        id
    }

    fn predeclare_block_items(&mut self, stmts: &[AstExpr<'a>]) -> HashMap<usize, VarId> {
        let mut pre_vars = HashMap::new();

        for (i, stmt) in stmts.iter().enumerate() {
            if let AstExpr::Func { name: Some(n), .. }=stmt {
                let id = self.insert_var(n);
                pre_vars.insert(i, id);
            }
        }

        pre_vars
    }

    fn resolve_block_labels(&mut self, stmts: &[AstExpr<'a>]) -> Result<HashMap<usize, LabelId>, HirError> {
        let mut seen = HashSet::new();
        let mut ids = HashMap::new();
        for (i, stmt) in stmts.iter().enumerate() {
            if let AstExpr::Label(name, loc) = stmt {
                if !seen.insert(*name) {
                    return Err(HirError::new(*loc, HirErrorType::LabelDupl((*name).to_string())));
                }
                let id = self.alloc_label();
                self.label_scopes.last_mut().unwrap().insert(name, id);
                ids.insert(i, id);
            }
        }
        Ok(ids)
    }

    fn lookup_label(&self, name: &str) -> Option<LabelId> {
        self.label_scopes.iter().rev().find_map(|s| s.get(name).copied())
    }
}

pub fn lower_ast_to_hir<'a>(exprs: &[AstExpr<'a>]) -> Result<Vec<HirExpr<'a>>, HirError> {
    let mut ctx = AstToHirCtx::new();
    lower_ast_seq(exprs, &mut ctx)
}

fn lower_ast_seq<'a>(
    exprs: &[AstExpr<'a>],
    ctx: &mut AstToHirCtx<'a>,
) -> Result<Vec<HirExpr<'a>>, HirError> {
    let pre_vars = ctx.predeclare_block_items(exprs);
    let label_ids = ctx.resolve_block_labels(exprs)?;
    let mut out = Vec::with_capacity(exprs.len());

    for (i, expr) in exprs.iter().enumerate() {
        match expr {
            AstExpr::VarDecl { name, init, loc } => {
                // let no_writeback = init
                //     .as_ref()
                //     .map(|e| matches!(e.as_ref(), AstExpr::Array(_, _) | AstExpr::Dict(_, _)))
                //     .unwrap_or(false);

                let init_hir = if let Some(x)=init {
                    Some(Box::new(lower_ast_expr(x, ctx)?))
                } else {
                    None
                };

                let id = ctx.insert_var(name);
                out.push(HirExpr::VarDecl {id,name,init: init_hir,
                    // no_writeback,
                    loc: *loc,
                });
            }
            AstExpr::Func {name,params,variadic,body,loc,} => {
                let var_id = pre_vars.get(&i).copied().or_else(|| name.map(|n| ctx.insert_var(n)));
                out.push(lower_ast_func(var_id, *name, params, *variadic, body, *loc, ctx)?);
            }
            AstExpr::Label(name, loc) => {
                let id = label_ids[&i];
                out.push(HirExpr::Label(id, name, *loc));
            }
            _ => out.push(lower_ast_expr(expr, ctx)?),
        }
    }
    Ok(out)
}

fn lower_ast_scoped_block<'a>(
    exprs: &[AstExpr<'a>],
    ctx: &mut AstToHirCtx<'a>,
) -> Result<Vec<HirExpr<'a>>, HirError> {
    ctx.scopes.push(HashMap::new());
    ctx.label_scopes.push(HashMap::new());
    let res = lower_ast_seq(exprs, ctx);
    ctx.label_scopes.pop();
    ctx.scopes.pop();
    res
}

fn lower_ast_func<'a>(
    var_id: Option<VarId>,
    name: Option<&'a str>,
    params: &[&'a str],
    variadic: bool,
    body: &[AstExpr<'a>],
    loc: Loc,
    ctx: &mut AstToHirCtx<'a>,
) -> Result<HirExpr<'a>, HirError> {
    ctx.scopes.push(HashMap::new());
    // ctx.label_scopes.push(HashMap::new());

    let saved_label_scopes = std::mem::replace(&mut ctx.label_scopes, vec![HashMap::new()]);
    let saved_loop = ctx.loop_depth;
    let saved_cond = ctx.in_loop_cond_depth;

    ctx.loop_depth = 0;
    ctx.in_loop_cond_depth = 0;
    ctx.func_depth += 1;

    let mut hir_params = Vec::with_capacity(params.len());

    for &p in params {
        let pid = ctx.insert_var(p);
        hir_params.push((pid, p));
    }

    let body_res = lower_ast_seq(body, ctx);

    ctx.func_depth -= 1;

    ctx.loop_depth = saved_loop;
    ctx.in_loop_cond_depth = saved_cond;
    ctx.label_scopes = saved_label_scopes;

    // ctx.label_scopes.pop();
    ctx.scopes.pop();

    Ok(HirExpr::Func {
        var_id,
        name,
        params: hir_params,
        variadic,
        body: body_res?,
        loc,
    })
}

fn lower_ast_step<'a>(step: &AccessStep<'a>, ctx: &mut AstToHirCtx<'a>) -> Result<HirAccessStep<'a>, HirError> {
    Ok(match step {
        AccessStep::FieldName(n, l) => HirAccessStep::FieldName(n, *l),
        AccessStep::FieldIndex(i, l) => HirAccessStep::FieldIndex(*i, *l),
        AccessStep::Index(e, l) => HirAccessStep::Index(lower_ast_expr(e, ctx)?, *l),
        AccessStep::Call(args, l) => {
            let mut hargs = Vec::with_capacity(args.len());
            for a in args {
                hargs.push(lower_ast_expr(a, ctx)?);
            }
            HirAccessStep::Call(hargs, *l)
        }
        AccessStep::CallField(n, args, l) => {
            let mut hargs = Vec::with_capacity(args.len());
            for a in args {
                hargs.push(lower_ast_expr(a, ctx)?);
            }
            HirAccessStep::CallField(n, hargs, *l)
        }
    })
}

fn lower_ast_expr<'a>(expr: &AstExpr<'a>, ctx: &mut AstToHirCtx<'a>) -> Result<HirExpr<'a>, HirError> {
    match expr {
        AstExpr::Nil(l) => Ok(HirExpr::Nil(*l)),
        AstExpr::Void(l) => Ok(HirExpr::Void(*l)),
        AstExpr::Bool(v, l) => Ok(HirExpr::Bool(*v, *l)),
        AstExpr::Int(v, l) => Ok(HirExpr::Int(*v, *l)),
        AstExpr::Float(v, l) => Ok(HirExpr::Float(*v, *l)),
        AstExpr::String(v, l) => Ok(HirExpr::String(Cow::Borrowed(v), *l)),
        AstExpr::Include(p, l) => Ok(HirExpr::Include(p, *l)),

        AstExpr::Var(name, loc) => Ok(match ctx.lookup_var(name) {
            Some(id) => HirExpr::LocalVar{id, allow_undefined:false,loc:*loc},
            None => HirExpr::GlobalConst{ name, allow_undefined: false, loc: *loc },
        }),

        AstExpr::Unary { op, expr, loc } => Ok(HirExpr::Unary {
            op,
            expr: Box::new(lower_ast_expr(expr, ctx)?),
            loc: *loc,
        }),

        AstExpr::Binary { op, lhs, rhs, loc } => Ok(HirExpr::Binary {
            op,
            lhs: Box::new(lower_ast_expr(lhs, ctx)?),
            rhs: Box::new(lower_ast_expr(rhs, ctx)?),
            loc: *loc,
        }),

        AstExpr::ShortCircuit { is_or, terms, loc } => {
            let mut hterms = Vec::with_capacity(terms.len());
            for t in terms {
                hterms.push(lower_ast_expr(t, ctx)?);
            }
            Ok(HirExpr::ShortCircuit {
                is_or: *is_or,
                terms: hterms,
                loc: *loc,
            })
        }

        AstExpr::GetChain { base, chain } => {
            let hbase = Box::new(lower_ast_expr(base, ctx)?);
            let mut hchain = Vec::with_capacity(chain.len());
            for s in chain {
                hchain.push(lower_ast_step(s, ctx)?);
            }
            Ok(HirExpr::GetChain { base: hbase, chain: hchain })
        }

        AstExpr::SetChain {
            base,
            chain,
            compound_op,
            rhs,
            op_loc,
        } => {
            let hbase = Box::new(lower_ast_expr(base, ctx)?);
            let mut hchain = Vec::with_capacity(chain.len());
            for s in chain {
                hchain.push(lower_ast_step(s, ctx)?);
            }
            Ok(HirExpr::SetChain {
                base: hbase,
                chain: hchain,
                compound_op: *compound_op,
                rhs: Box::new(lower_ast_expr(rhs, ctx)?),
                op_loc: *op_loc,
            })
        }

        AstExpr::VarDecl { name, init, loc } => {
            // let no_writeback = init
            //     .as_ref()
            //     .map(|e| matches!(e.as_ref(), AstExpr::Array(_, _) | AstExpr::Dict(_, _)))
            //     .unwrap_or(false);
            let init_hir = match init {
                Some(e) => Some(Box::new(lower_ast_expr(e, ctx)?)),
                None => None,
            };
            let id = ctx.insert_var(name);
            Ok(HirExpr::VarDecl {
                id,
                name,
                init: init_hir,
                // no_writeback,
                loc: *loc,
            })
        }
        AstExpr::SetVar {
            name,
            compound_op,
            rhs,
            name_loc,
            op_loc,
        } => {
            let Some(id) = ctx.lookup_var(name) else {
                return Err(HirError::new(
                    *name_loc,
                    HirErrorType::VarNotDecl((*name).to_string()),
                ));
            };
            let mut rhs_hir = lower_ast_expr(rhs, ctx)?;
            if let Some(op) = compound_op {
                rhs_hir = HirExpr::Binary {
                    op,
                    lhs: Box::new(HirExpr::LocalVar{id, allow_undefined:false, loc:*name_loc}),
                    rhs: Box::new(rhs_hir),
                    loc: *op_loc,
                };
            }
            Ok(HirExpr::SetLocal {
                id,
                rhs: Box::new(rhs_hir),
                loc: *name_loc,
            })
        }
        AstExpr::Block(stmts, loc) => Ok(HirExpr::Block(lower_ast_scoped_block(stmts, ctx)?, *loc)),
        AstExpr::IfChain {
            branches,
            else_body,
            loc,
        } => {
            let mut hbranches = Vec::with_capacity(branches.len());
            for (cond, body) in branches {
                hbranches.push((
                    lower_ast_expr(cond, ctx)?,
                    lower_ast_scoped_block(body, ctx)?,
                ));
            }
            let helse = match else_body {
                Some(eb) => Some(lower_ast_scoped_block(eb, ctx)?),
                None => None,
            };
            Ok(HirExpr::IfChain {
                branches: hbranches,
                else_body: helse,
                loc: *loc,
            })
        }
        AstExpr::While { cond, body, loc } => {
            ctx.in_loop_cond_depth += 1;
            let cond_res = lower_ast_expr(cond, ctx);
            ctx.in_loop_cond_depth -= 1;
            let cond_hir = cond_res?;
            ctx.loop_depth += 1;
            let body_res = lower_ast_scoped_block(body, ctx);
            ctx.loop_depth -= 1;
            let mut loop_stmts = vec![HirExpr::IfChain {
                branches: vec![(
                    HirExpr::Unary {
                        op: "not",
                        expr: Box::new(cond_hir),
                        loc: *loc,
                    },
                    vec![HirExpr::Break(*loc)],
                )],
                else_body: None,
                loc: *loc,
            }];
            loop_stmts.extend(body_res?);
            Ok(HirExpr::Loop {
                body: loop_stmts,
                step: None,
                loc: *loc,
            })
        }
        AstExpr::Loop { body, loc } => {
            ctx.loop_depth += 1;
            let body_res = lower_ast_scoped_block(body, ctx);
            ctx.loop_depth -= 1;
            Ok(HirExpr::Loop {
                body: body_res?,
                step: None,
                loc: *loc,
            })
        }
        AstExpr::ForRange {
            var,
            from,
            to,
            inclusive,
            body,
            loc,
        } => {
            let from_hir = lower_ast_expr(from, ctx)?;
            let to_hir = lower_ast_expr(to, ctx)?;
            ctx.scopes.push(HashMap::new());
            ctx.label_scopes.push(HashMap::new());
            let limit_id = ctx.alloc_var();
            let var_id = ctx.insert_var(var);
            ctx.loop_depth += 1;
            let body_res = lower_ast_scoped_block(body, ctx);
            ctx.loop_depth -= 1;
            ctx.label_scopes.pop();
            ctx.scopes.pop();
            let cmp_op = if *inclusive { "gt" } else { "ge" };
            let mut loop_stmts = vec![HirExpr::IfChain {
                branches: vec![(
                    HirExpr::Binary {
                        op: cmp_op,
                        lhs: Box::new(HirExpr::LocalVar{id:var_id, allow_undefined:false, loc:*loc}),
                        rhs: Box::new(HirExpr::LocalVar{id:limit_id, allow_undefined:false, loc:*loc}),
                        loc: *loc,
                    },
                    vec![HirExpr::Break(*loc)],
                )],
                else_body: None,
                loc: *loc,
            }];
            loop_stmts.extend(body_res?);
            let step_stmts = vec![HirExpr::SetLocal {
                id: var_id,
                rhs: Box::new(HirExpr::Binary {
                    op: "add",
                    lhs: Box::new(HirExpr::LocalVar{id:var_id, allow_undefined:false,loc:*loc}),
                    rhs: Box::new(HirExpr::Int(1, *loc)),
                    loc: *loc,
                }),
                loc: *loc,
            }];
            Ok(HirExpr::Block(
                vec![
                    HirExpr::VarDecl {
                        id: limit_id,
                        name: "$for_limit",
                        init: Some(Box::new(to_hir)),
                        // no_writeback: false,
                        loc: *loc,
                    },
                    HirExpr::VarDecl {
                        id: var_id,
                        name: var,
                        init: Some(Box::new(from_hir)),
                        // no_writeback: false,
                        loc: *loc,
                    },
                    HirExpr::Loop {
                        body: loop_stmts,
                        step: Some(step_stmts),
                        loc: *loc,
                    },
                ],
                *loc,
            ))
        }
        AstExpr::Break(loc) => {
            if ctx.loop_depth == 0 {
                return Err(HirError::new(*loc, HirErrorType::BreakNotInLoop));
            }
            Ok(HirExpr::Break(*loc))
        }
        AstExpr::Continue(loc) => {
            if ctx.loop_depth == 0 || ctx.in_loop_cond_depth > 0 {
                return Err(HirError::new(*loc, HirErrorType::ContinueNotInLoop));
            }
            Ok(HirExpr::Continue(*loc))
        }
        AstExpr::Return(val, loc) => {
            if ctx.func_depth == 0 {
                return Err(HirError::new(*loc, HirErrorType::ReturnNotInFunc));
            }
            let hval = match val {
                Some(v) => Some(Box::new(lower_ast_expr(v, ctx)?)),
                None => None,
            };
            Ok(HirExpr::Return(hval, *loc))
        }
        AstExpr::Label(name, loc) => {
            let id = ctx.alloc_label();
            ctx.label_scopes.last_mut().unwrap().insert(name, id);
            Ok(HirExpr::Label(id, name, *loc))
        }
        AstExpr::Goto(name, loc) => {
            let Some(id) = ctx.lookup_label(name) else {
                return Err(HirError::new(
                    *loc,
                    HirErrorType::LabelNotFound((*name).to_string()),
                ));
            };
            Ok(HirExpr::Goto(id, *loc))
        }
        AstExpr::Func {
            name,
            params,
            variadic,
            body,
            loc,
        } => {
            let var_id = name.map(|n| ctx.insert_var(n));
            lower_ast_func(var_id, *name, params, *variadic, body, *loc, ctx)
        }
        AstExpr::CallFunc { name, args, loc } => {
            let mut hargs = Vec::with_capacity(args.len());
            for a in args {
                hargs.push(lower_ast_expr(a, ctx)?);
            }
            if let Some(id) = ctx.lookup_var(name) {
                Ok(HirExpr::CallVal {
                    callee: Box::new(HirExpr::LocalVar{id, allow_undefined:false,loc:*loc}),
                    call_name: Some(name),
                    args: hargs,
                    loc: *loc,
                })
            } else {
                Ok(HirExpr::CallMethod {
                    name,
                    args: hargs,
                    const_fallback:true,
                    loc: *loc,
                })
            }
        }
        AstExpr::CallVal { callee, args, loc } => {
            let hcallee = Box::new(lower_ast_expr(callee, ctx)?);
            let mut hargs = Vec::with_capacity(args.len());
            for a in args {
                hargs.push(lower_ast_expr(a, ctx)?);
            }
            Ok(HirExpr::CallVal {
                callee: hcallee,
                call_name: None,
                args: hargs,
                loc: *loc,
            })
        }
        AstExpr::Array(elems, loc) => {
            let mut helems = Vec::with_capacity(elems.len());
            for e in elems {
                helems.push(lower_ast_expr(e, ctx)?);
            }
            Ok(HirExpr::Array(helems, *loc))
        }
        AstExpr::Dict(entries, loc) => {
            let mut hentries = Vec::with_capacity(entries.len());
            for (k, v) in entries {
                hentries.push((lower_ast_expr(k, ctx)?, lower_ast_expr(v, ctx)?));
            }
            Ok(HirExpr::Dict(hentries, *loc))
        }
        AstExpr::Format {
            has_prefix,
            items,
            extra_args,
            loc,
        } => lower_ast_format(*has_prefix, items, extra_args, *loc, ctx),
        AstExpr::Print { expr, newline, loc } => {
            let hexpr = lower_ast_expr(expr, ctx)?;

            let mut stmts = vec![HirExpr::CallMethod {
                name: "stdout",
                args: vec![hexpr],
                const_fallback:false,
                loc: *loc,
            }];

            if *newline {
                stmts.push(HirExpr::CallMethod {
                    name: "stdout",
                    args: vec![HirExpr::String(Cow::Borrowed("\n"), *loc)],
                    const_fallback:false,
                    loc: *loc,
                });
            }

            stmts.push(HirExpr::Void(*loc)); //for future checking in fold
            Ok(HirExpr::Block(stmts, *loc))
        }
    }
}

fn lower_format_value<'a>(
    mut cur: HirExpr<'a>,
    spec: &FormatSpec,
    star_prec: Option<&AstExpr<'a>>,
    loc: Loc,
    ctx: &mut AstToHirCtx<'a>,
) -> Result<HirExpr<'a>, HirError> {
    if *spec == FormatSpec::default() {
        return Ok(cur);
    }
    if *spec == (FormatSpec { ty: FormatType::Debug, ..Default::default() }) {
        return Ok(HirExpr::CallMethod {
            name: "string",
            args: vec![cur],
            const_fallback: false,
            loc,
        });
    }
    let prec_expr = match (&spec.precision, star_prec) {
        (Some(FormatPrecision::Integer(p)), _) => Some(HirExpr::Int(*p as i64, loc)),
        (Some(FormatPrecision::Star), Some(expr)) => Some(lower_ast_expr(expr, ctx)?),
        _ => None,
    };

    cur = match spec.ty {
        FormatType::Display => {
            if let Some(p) = prec_expr {
                HirExpr::CallMethod {
                    name: "fmt_prec",
                    args: vec![cur, p],
                    const_fallback: false,
                    loc,
                }
            } else {
                cur
            }
        }
        FormatType::Debug => {
            let dbg_val = HirExpr::CallMethod {
                name: "string",
                args: vec![cur],
                const_fallback: false,
                loc,
            };
            if let Some(p) = prec_expr {
                HirExpr::CallMethod {
                    name: "fmt_prec",
                    args: vec![dbg_val, p],
                    const_fallback: false,
                    loc,
                }
            } else {
                dbg_val
            }
        }
        FormatType::Octal
        | FormatType::LowerHex
        | FormatType::UpperHex
        | FormatType::Binary => {
            let ty_fn = match spec.ty {
                FormatType::Octal => "fmt_oct",
                FormatType::LowerHex => "fmt_hex",
                FormatType::UpperHex => "fmt_upper_hex",
                FormatType::Binary => "fmt_bin",
                _ => unreachable!(),
            };
            HirExpr::CallMethod {
                name: ty_fn,
                args: vec![cur],
                const_fallback: false,
                loc,
            }
        }
        FormatType::LowerExp | FormatType::UpperExp => {
            let exp_fn = match spec.ty {
                FormatType::LowerExp => "fmt_exp",
                FormatType::UpperExp => "fmt_upper_exp",
                _ => unreachable!(),
            };
            let mut args = vec![cur];
            if let Some(p) = prec_expr {
                args.push(p);
            }
            HirExpr::CallMethod {
                name: exp_fn,
                args,
                const_fallback: false,
                loc,
            }
        }
    };

    if spec.sign == Some(FormatSign::Plus) {
        cur = HirExpr::CallMethod {
            name: "fmt_sign_plus",
            args: vec![cur],
            const_fallback: false,
            loc,
        };
    }

    if spec.width.is_some() || spec.fill.is_some() || spec.align.is_some() || spec.zero_pad {
        let width_expr = HirExpr::Int(spec.width.unwrap_or(0) as i64, loc);
        let fill_str = spec.fill.unwrap_or(' ').to_string();
        let fill_expr = HirExpr::String(Cow::Owned(fill_str), loc);
        let align_code = match spec.align {
            None => -1,
            Some(FormatAlign::Left) => 0,
            Some(FormatAlign::Center) => 1,
            Some(FormatAlign::Right) => 2,
        };
        let align_expr = HirExpr::Int(align_code, loc);
        let zero_expr = HirExpr::Bool(spec.zero_pad, loc);

        cur = HirExpr::CallMethod {
            name: "fmt_pad",
            args: vec![cur, width_expr, fill_expr, align_expr, zero_expr],
            const_fallback: false,
            loc,
        };
    }

    Ok(cur)
}

fn lower_ast_format<'a>(
    _has_prefix: bool,
    items: &[FormatArg<'a>],
    extra_args: &[AstExpr<'a>],
    loc: Loc,
    ctx: &mut AstToHirCtx<'a>,
) -> Result<HirExpr<'a>, HirError> {
    let mut acc = HirExpr::String(Cow::Borrowed(""), loc);
    let append_str = |acc: HirExpr<'a>, rhs: HirExpr<'a>, l: Loc| HirExpr::Binary {
        op: "add",
        lhs: Box::new(acc),
        rhs: Box::new(rhs),
        loc: l,
    };
    for item in items {
        match item {
            FormatArg::Text(t) => {
                acc = append_str(acc, HirExpr::String(Cow::Borrowed(t), loc), loc);
            }
            FormatArg::Positional {
                expr,
                loc: ploc,
                spec,
                star_prec,
            } => {
                let val_hir = lower_ast_expr(expr, ctx)?;
                let formatted =
                    lower_format_value(val_hir, spec, star_prec.as_deref(), *ploc, ctx)?;
                acc = append_str(acc, formatted, *ploc);
            }
            FormatArg::Var {
                name,
                loc: vloc,
                chain,
                spec,
                star_prec,
            } => {
                let mut cur = match ctx.lookup_var(name) {
                    Some(id) => HirExpr::LocalVar {
                        id,
                        allow_undefined: true,
                        loc: *vloc,
                    },
                    None => HirExpr::GlobalConst {
                        name,
                        allow_undefined: true,
                        loc: *vloc,
                    },
                };
                for step in chain {
                    let access = match step {
                        FormatAccess::Field(FormatFieldType::Name(n), fl) => {
                            HirAccessStep::FieldName(n, *fl)
                        }
                        FormatAccess::Field(FormatFieldType::Index(i), fl) => {
                            HirAccessStep::FieldIndex(*i, *fl)
                        }
                        FormatAccess::Index(i, il) => {
                            HirAccessStep::Index(HirExpr::Int(*i, *il), *il)
                        }
                    };
                    cur = HirExpr::GetChain {
                        base: Box::new(cur),
                        chain: vec![access],
                    };
                }
                let formatted =
                    lower_format_value(cur, spec, star_prec.as_deref(), *vloc, ctx)?;
                acc = append_str(acc, formatted, *vloc);
            }
        }
    }
    for arg in extra_args {
        let val_hir = lower_ast_expr(arg, ctx)?;
        acc = append_str(acc, val_hir, loc);
    }
    Ok(acc)
}



struct HirToLirCtx<'a> {
    resolution: HirResolution,
    var_access: HashMap<VarId, LirAccessVar<'a>>,
    // next_synth_label: usize,
    // scope_to_lir_node: Vec<usize>,
    next_scope_id: usize,
    scope_to_lir_node: HashMap<ScopeId, usize>,
}

impl<'a> HirToLirCtx<'a> {
    fn new(resolution: HirResolution) -> Self {
        // let next_synth_label = resolution.next_label_id;

        let mut scope_to_lir_node = HashMap::new();
        scope_to_lir_node.insert(ScopeId(0), 0); // Root scope -> Lir node 0

        Self {
            resolution,
            var_access: HashMap::new(),
            // next_synth_label: usize::MAX,
            // // scope_to_lir_node: vec![0],

            // next_synth_label,
            next_scope_id: 1,
            scope_to_lir_node,
        }
    }

    fn record_scope(&mut self, lir_node_ind: usize) -> ScopeId {
        let id = ScopeId(self.next_scope_id);
        self.next_scope_id += 1;
        self.scope_to_lir_node.insert(id, lir_node_ind);
        id
    }
    fn alloc_synth_label(&mut self) -> usize {
        // let id = self.next_synth_label;
        // // self.next_synth_label -= 1;
        // self.next_synth_label += 1;
        let id = self.resolution.next_label_id;
        self.resolution.next_label_id += 1;
        id
    }

    // fn var_is_ref(&self, id: VarId) -> bool {
    //     self.resolution.vars.get(&id).is_some_and(|v| v.is_ref)
    // }

    fn lookup_var_access(&self, id: VarId) -> LirAccessVar<'a> {
        self.var_access[&id]
    }

    // fn start_block(&mut self, lir: &mut Lir<'a>, label: Option<&'a str>, loc: Loc) {
    //     lir.block_start(label, loc);
    //     self.scope_to_lir_node.push(lir.body_node_ind);
    // }

    fn bind_var(&mut self, id: VarId, lir: &mut Lir<'a>, loc: Loc) -> LirAccessVar<'a> {
        match self.resolution.vars[&id].storage {
            // VarStorage::Env { owner_node, slot_ind } => {
            //     let access = LirAccessVar::Env { owner_node, slot_ind };
            //     self.var_access.insert(id, access);
            //     access
            // }
            VarStorage::Env { owner_scope, slot_ind } => {
                let owner_node = self.scope_to_lir_node[&owner_scope];
                let access = LirAccessVar::Env { owner_node, slot_ind };
                self.var_access.insert(id, access);
                access
            }

            VarStorage::Local { .. } => {
                let access = lir.decl_local(false, loc);
                self.var_access.insert(id, access);
                access
            }
            _ => unreachable!(),
        }
    }

}

fn predeclare_hir_seq<'a>(
    exprs: &'a [HirExpr<'a>],
    lir: &mut Lir<'a>,
    ctx: &mut HirToLirCtx<'a>,
) {
    for expr in exprs {
        if let HirExpr::Func { var_id: Some(id), loc, .. } = expr {
            if !ctx.var_access.contains_key(id) {
                // let is_ref = ctx.var_is_ref(*id);
                // let access = lir.decl_local(is_ref,*loc);
                let access = ctx.bind_var(*id, lir, *loc);

                debug_assert_eq!(
                    access,
                    match ctx.resolution.vars[&id].storage {
                        VarStorage::Local { local_ind,.. } => LirAccessVar::Local {
                            // node_ind, //: ctx.scope_to_lir_node[node_ind],
                            node_ind: lir.body_node_ind,
                            local_ind,
                        },
                        // VarStorage::Env{ owner_node, slot_ind } => LirAccessVar::Env { owner_node, slot_ind, },
                        VarStorage::Env { owner_scope, slot_ind } => LirAccessVar::Env {
                            owner_node: ctx.scope_to_lir_node[&owner_scope],
                            slot_ind,
                        },
                        other => panic!("expected Local storage for {:?}, got {:?}", id, other),
                    },
                    "node_ind/local_ind mismatch for {:?}",
                    id,
                );
                ctx.var_access.insert(*id, access);
            }
        }
    }
}

fn lower_hir_seq<'a>(
    exprs: &'a [HirExpr<'a>],
    lir: &mut Lir<'a>,
    ctx: &mut HirToLirCtx<'a>,
) -> Result<(), HirError> {
    predeclare_hir_seq(exprs, lir, ctx);

    for (i, expr) in exprs.iter().enumerate() {
        lower_hir_expr(expr, lir, ctx)?;

        if i + 1 < exprs.len() {
            lir.result_void();
        }
    }
    Ok(())
}

pub fn lower_hir_to_lir<'a>(exprs: &'a [HirExpr<'a>], lir: &mut Lir<'a>) -> Result<(), HirError> {
    let resolution = resolve_hir(exprs);
    let mut ctx = HirToLirCtx::new(resolution);
    lower_hir_seq(exprs, lir, &mut ctx)?;
    // lir.init_envs(&ctx.resolution.node_env_slots);

    let lir_node_env_slots: HashMap<usize, usize> = ctx.resolution.node_env_slots.iter()
        .map(|(scope_id, &slots)| (ctx.scope_to_lir_node[scope_id], slots))
        .collect();
    lir.init_envs(&lir_node_env_slots);

    Ok(())
}


fn lower_hir_step<'a>(
    step: &'a HirAccessStep<'a>,
    lir: &mut Lir<'a>,
    ctx: &mut HirToLirCtx<'a>,
) -> Result<(), HirError> {
    match step {
        HirAccessStep::FieldName(name, loc) => {
            lir.stack_param_push(*loc);
            lir.result_string(name, *loc);
            lir.stack_param_push(*loc);
            lir.stack_swap(*loc);
            lir.call_method("_field", 2, false,*loc);
        }
        HirAccessStep::FieldIndex(idx, loc) => {
            lir.stack_param_push(*loc);
            lir.result_int(*idx);
            lir.stack_param_push(*loc);
            lir.stack_swap(*loc);
            lir.call_method("_field", 2, false, *loc);
        }
        HirAccessStep::Index(idx_expr, loc) => {
            lir.stack_param_push(*loc);
            lower_hir_expr(idx_expr, lir, ctx)?;
            lir.stack_param_push(*loc);
            lir.stack_swap(*loc);
            lir.call_method("_index", 2, false, *loc);
        }
        HirAccessStep::Call(args, loc) => {
            lir.block_start(None, *loc);
            let self_var = lir.alloc_temp();
            lir.set_var(self_var, true, *loc);

            for arg in args.iter().rev() {
                lower_hir_expr(arg, lir, ctx)?;
                lir.stack_param_push(*loc);
            }

            lir.get_var(self_var, true, *loc);
            lir.call_result(args.len(), None, true,*loc);
            lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
        }
        // HirAccessStep::CallField(field_name, args, loc) => {
        //     lir.block_start(None, *loc);

        //     let self_var = lir.alloc_temp();
        //     lir.set_var(self_var, true, *loc);

        //     lir.block_start(None, *loc);

        //     for arg in args.iter().rev() {
        //         lower_hir_expr(arg, lir, ctx)?;
        //         lir.stack_param_push(*loc);
        //     }

        //     lir.get_var(self_var, true, *loc);
        //     lir.stack_param_push(*loc);
        //     lir.try_call_method(field_name, args.len() + 1, *loc).map_err(|e| HirError::from_lir(*loc, e))?;

        //     lir.to_block_end(JmpCond::NotUndefined, 0, *loc).map_err(|e| HirError::from_lir(*loc, e))?;

        //     lir.result_string(field_name, *loc);
        //     lir.stack_param_push(*loc);
        //     lir.stack_swap(*loc);
        //     lir.call_method("_field", 2, false, *loc).map_err(|e| HirError::from_lir(*loc, e))?;

        //     lir.call_result(args.len(), Some(field_name), *loc).map_err(|e| HirError::from_lir(*loc, e))?;

        //     lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
        //     lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
        // }
        // HirAccessStep::CallField(field_name, args, loc) => {
        //     let e = |err| HirError::from_lir(*loc, err);
        //     let total_params = args.len() + 1;
        //     let fallback_label = ctx.alloc_synth_label();
        //     let end_label = ctx.alloc_synth_label();

        //     lir.block_start(None, *loc);
        //     let self_var = lir.alloc_temp();
        //     lir.set_var(self_var, true, *loc);

        //     for arg in args.iter().rev() {
        //         lower_hir_expr(arg, lir, ctx)?;
        //         lir.stack_param_push(*loc);
        //     }
        //     lir.get_var(self_var, true, *loc);
        //     lir.stack_param_push(*loc);

        //     lir.resolve_method(field_name, total_params, *loc).map_err(e)?;
        //     lir.goto(JmpCond::HasNotMethod, fallback_label, *loc);

        //     lir.call_resolved_method(field_name, total_params, *loc).map_err(e)?;
        //     lir.goto(JmpCond::None, end_label, *loc);

        //     lir.label(fallback_label, *loc);
        //     lir.result_string(field_name, *loc);
        //     lir.stack_param_push(*loc);
        //     lir.stack_swap(*loc).map_err(e)?;
        //     lir.call_method("_field", 2, false, *loc).map_err(e)?;
        //     lir.call_result(args.len(), Some(field_name), *loc).map_err(e)?;

        //     lir.label(end_label, *loc);
        //     lir.block_end().map_err(e)?;
        // }
 HirAccessStep::CallField(field_name, args, loc) => {
    let e = |err| HirError::from_lir(*loc, err);
    let total_params = args.len() + 1;
    let fallback_label = ctx.alloc_synth_label();
    let end_label = ctx.alloc_synth_label();

    lir.block_start(None, *loc);
    let self_var = lir.alloc_temp();
    lir.set_var(self_var, true, *loc);


    //params
    for arg in args.iter().rev() {
        lower_hir_expr(arg, lir, ctx)?;
        lir.stack_param_push(*loc);
    }

    //
    lir.get_var(self_var, true, *loc); //[args..]
    lir.stack_param_push(*loc); ////[args..,self]

    lir.resolve_method(field_name, total_params, *loc); //[args..,self]
    // Jumps to `fallback_label` with `total_params` still on the stack.
    lir.goto(JmpCond::HasNotMethod, fallback_label, 0,*loc); //[args..,self]

    // Method path: `pop_params = false` keeps `stack_pushed_num` at `total_params`
    // for `fallback_label` below, while at runtime `CallResult` pops `total_params`.

    // lir.call_resolved_method(field_name, total_params, false, *loc); //[args..,self]
    // lir.pop_params(1, *loc); //[args..]

    lir.call_resolved_method(field_name, total_params, true, *loc); // => []

    lir.goto(JmpCond::None, end_label, 0,*loc); //[args..]

    // Fallback path: `self` is on top of stack, `args` are underneath.
    lir.label(fallback_label, *loc); //[args..,self]
    lir.result_string(field_name, *loc);
    lir.stack_param_push(*loc); //[args..,self,field_name]
    lir.stack_swap(*loc); //[args..,field_name,self]
    lir.call_method("_field", 2, false, *loc); //=> [args..,]
    // lir.call_result(args.len(), Some(field_name), false,*loc); //[args..,]
    lir.call_result(args.len(), Some(field_name), true,*loc); //=>[]

    // lir.pop_params(args.len(), *loc); //[]
    lir.label(end_label, *loc); //[args..,]
    // lir.pop_params(args.len(), *loc); //[]
    lir.block_end().map_err(e)?;
}




    }
    Ok(())
}

fn lower_hir_step_key<'a>(
    step: &'a HirAccessStep<'a>,
    lir: &mut Lir<'a>,
    ctx: &mut HirToLirCtx<'a>,
) -> Result<(Loc, bool), HirError>
{
    match step {
        HirAccessStep::FieldName(name, loc) => {
            lir.result_string(name, *loc);
            Ok((*loc, true))
        }
        HirAccessStep::FieldIndex(idx, loc) => {
            lir.result_int(*idx);
            Ok((*loc, true))
        }
        HirAccessStep::Index(idx_expr, loc) => {
            lower_hir_expr(idx_expr, lir, ctx)?;
            Ok((*loc, false))
        }
        _ => {unreachable!();}
    }
}

fn lower_hir_expr<'a>(
    expr: &'a HirExpr<'a>,
    lir: &mut Lir<'a>,
    ctx: &mut HirToLirCtx<'a>,
) -> Result<(), HirError>
{
    match expr {
        HirExpr::Nil(_) => lir.result_nil(),
        HirExpr::Void(_) => lir.result_void(),
        HirExpr::Bool(v, _) => lir.result_bool(*v),
        HirExpr::Int(v, _) => lir.result_int(*v),
        HirExpr::Float(v, _) => lir.result_float(*v),
        HirExpr::String(v, loc) => lir.result_string(v, *loc),
        HirExpr::Include(path, loc) => lir.include(path, *loc),
        HirExpr::LocalVar{id, loc,allow_undefined} => {
            let var = ctx.lookup_var_access(*id);
            lir.get_var(var, *allow_undefined, *loc);
        }
        HirExpr::GlobalConst{name, allow_undefined, loc} => {
            lir.get_var(LirAccessVar::Const{name}, *allow_undefined, *loc);
        }
        HirExpr::VarDecl {id,init,loc,..} => {
            // let is_ref = ctx.var_is_ref(*id);
            // let access = lir.decl_local(is_ref,*loc);
            let access = ctx.bind_var(*id, lir, *loc);

            debug_assert_eq!(
                access,
                match ctx.resolution.vars[&id].storage {
                    VarStorage::Local { local_ind,.. } => LirAccessVar::Local {
                        // node_ind, //: ctx.scope_to_lir_node[node_ind],
                        node_ind: lir.body_node_ind,
                        local_ind,
                    },
                    // VarStorage::Env { owner_node, slot_ind } => LirAccessVar::Env {
                    //     owner_node,
                    //     slot_ind,
                    // },
                    VarStorage::Env { owner_scope, slot_ind } => LirAccessVar::Env {
                        owner_node: ctx.scope_to_lir_node[&owner_scope],
                         slot_ind,
                    },
                    other => panic!("expected Local storage for {:?}, got {:?}", id, other),
                },
                "node_ind/local_ind mismatch for {:?}",
                id,
            );
            ctx.var_access.insert(*id, access);

            if let Some(init_expr) = init {
                lower_hir_expr(init_expr, lir, ctx)?;
            } else {
                lir.result_nil();
            }

            lir.set_var(access, false, *loc);
        }
        HirExpr::SetLocal { id, rhs, loc  } => {
            let var = ctx.lookup_var_access(*id);
            lower_hir_expr(rhs, lir, ctx)?;
            lir.set_var(var, false, *loc);
        }
        HirExpr::Unary { op, expr, loc } => {
            lower_hir_expr(expr, lir, ctx)?;
            lir.stack_param_push(*loc);
            lir.call_method(op, 1, false, *loc);
        }
        HirExpr::Binary { op, lhs, rhs, loc } => {
            lower_hir_expr(lhs, lir, ctx)?;
            lir.stack_param_push(*loc);
            lower_hir_expr(rhs, lir, ctx)?;
            lir.stack_param_push(*loc);
            lir.stack_swap(*loc);
            lir.call_method(op, 2, false, *loc);
        }
        HirExpr::ShortCircuit { is_or, terms, loc } => {
            let cond = if *is_or { JmpCond::True } else { JmpCond::False };
            lir.block_start(None, *loc);

            if let Some((last, init)) = terms.split_last() {
                for term in init {
                    lower_hir_expr(term, lir, ctx)?;
                    lir.to_block_end(cond, 0,None, 0,*loc).map_err(|e| HirError::from_lir(*loc, e))?;
                }

                lower_hir_expr(last, lir, ctx)?;
            }

            lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
        }
        HirExpr::CallMethod { name, args, const_fallback, loc } => {
            for arg in args.iter().rev() {
                lower_hir_expr(arg, lir, ctx)?;
                lir.stack_param_push(*loc);
            }

            lir.call_method(name, args.len(),*const_fallback, *loc);
        }
        HirExpr::CallVal {callee,call_name,args,loc,} => {
            lower_hir_expr(callee, lir, ctx)?;
            lir.block_start(None, *loc);
            let self_var = lir.alloc_temp();
            lir.set_var(self_var, true, *loc);

            for arg in args.iter().rev() {
                lower_hir_expr(arg, lir, ctx)?;
                lir.stack_param_push(*loc);
            }

            lir.get_var(self_var, true, *loc);
            lir.call_result(args.len(), *call_name, true,*loc);
            lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
        }
        HirExpr::Array(elems, loc) => {
            lir.block_start(None, *loc);
            let d_var = lir.alloc_temp();
            lir.call_method("array", 0, false, *loc);
            lir.set_var(d_var, true, *loc);

            for elem in elems {
                lower_hir_expr(elem, lir, ctx)?;
                lir.stack_param_push(*loc);
                lir.get_var(d_var, true, *loc);
                lir.stack_param_push(*loc);
                lir.call_method("push", 2, false, *loc);
            }

            lir.get_var(d_var, true, *loc);
            lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
        }
        HirExpr::Dict(entries, loc) => {
            lir.block_start(None, *loc);
            let d_var = lir.alloc_temp();
            lir.call_method("dict", 0, false, *loc);
            lir.set_var(d_var, true, *loc);

            for (key, val) in entries {
                lower_hir_expr(val, lir, ctx)?;
                lir.stack_param_push(*loc);
                lower_hir_expr(key, lir, ctx)?;
                lir.stack_param_push(*loc);
                lir.get_var(d_var, true, *loc);
                lir.stack_param_push(*loc);
                lir.call_method("insert", 3, false, *loc);
            }

            lir.get_var(d_var, true, *loc);
            lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
        }
        HirExpr::GetChain { base, chain } => {
            lower_hir_expr(base, lir, ctx)?;

            for step in chain {
                lower_hir_step(step, lir, ctx)?;
            }
        }
        HirExpr::SetChain {base,chain,compound_op,rhs,op_loc,} => {
            let Some((target_step, prefix_steps)) = chain.split_last() else {
                return Err(HirError::new(*op_loc, HirErrorType::InvalidSetTarget));
            };

            let last_call_chain_ind = prefix_steps.iter().rposition(|s| {
                matches!(s, HirAccessStep::Call(..) | HirAccessStep::CallField(..))
            });

            let wb_start = last_call_chain_ind.map(|i| i + 1).unwrap_or(0);

            //self
            lower_hir_expr(base, lir, ctx)?;

            //gets/calls up to last call
            for step in &prefix_steps[..wb_start] {
                lower_hir_step(step, lir, ctx)?;
            }

            // Evaluate intermediate steps while keeping parent container & key on the param stack for writeback
            for step in &prefix_steps[wb_start..] {
                let (step_loc, is_field) = match step {
                    HirAccessStep::FieldName(_, l) | HirAccessStep::FieldIndex(_, l) => (*l, true),
                    HirAccessStep::Index(_, l) => (*l, false),
                    _ => unreachable!(),
                };

                let func = if is_field { "_field" } else { "_index" };

                lir.stack_param_push(step_loc); //container (for writeback)
                lir.stack_param_push(step_loc); //container (for get)

                lower_hir_step_key(step, lir, ctx)?; //key

                lir.stack_param_push(step_loc); //key (for writeback)
                lir.stack_param_push(step_loc); //key (for get)
                lir.stack_rot_left(step_loc);

                //(container, key)
                lir.call_method(func, 2, false, step_loc); //get, result = next container
            }

            // Evaluate final target key, optional compound op, and RHS
            lir.stack_param_push(*op_loc); // target container (for set)

            if compound_op.is_some() {
                lir.stack_param_push(*op_loc); // target container dup (for get)
            }

            let (target_loc, is_field) = lower_hir_step_key(target_step, lir, ctx)?; //target key
            let end_field_func = if is_field { "_field" } else { "_index" };

            lir.stack_param_push(target_loc); //target key (for set)

            if compound_op.is_some() {
                lir.stack_param_push(target_loc); //target key (for get)
                lir.stack_rot_left(target_loc);

                //(target_container, target_key)
                lir.call_method(end_field_func, 2, false, target_loc); //result = cur_val
                lir.stack_param_push(target_loc); //cur_val (for compound op)
            }

            lower_hir_expr(rhs, lir, ctx)?; //eval rhs

            if let Some(op_method) = compound_op {
                lir.stack_param_push(*op_loc); //rhs (for compound op)
                lir.stack_swap(*op_loc);

                //(current_value, rhs_value)
                lir.call_method(op_method, 2, false, *op_loc); //op(cur_val,rhs)
            }

            lir.stack_param_push(target_loc); //cur_val or op(cur_val,rhs)
            lir.stack_swap(target_loc);
            lir.stack_rot_left(target_loc);

            //(target_container, target_key, new_value)
            lir.call_method(end_field_func, 3, false, target_loc); //set target container, returnss void (stop) or updated target container

            // Write back modified copies up the chain; stop early if a setter mutates in-place (returns Void)
            let wb_end_label = ctx.alloc_synth_label();

            let wb_steps = &prefix_steps[wb_start..];

            for (rev_idx, step) in wb_steps.iter().rev().enumerate() {
                let (field_loc, is_field) = match step {
                    HirAccessStep::FieldName(_, l) | HirAccessStep::FieldIndex(_, l) => (*l, true),
                    HirAccessStep::Index(_, l) => (*l, false),
                    _ => unreachable!(),
                };

                let func = if is_field { "_field" } else { "_index" };
                let remaining_pops = (wb_steps.len() - rev_idx) * 2;

                lir.goto(JmpCond::Void, wb_end_label, remaining_pops,field_loc);
                lir.stack_param_push(field_loc); //updated target container
                lir.stack_swap(field_loc);
                lir.stack_rot_left(field_loc);

                //(parent_container, step_key, updated_child_container)
                lir.call_method(func, 3, false, field_loc); //result = updated_container or void(stop)
            }

            if last_call_chain_ind.is_none() {
                if let HirExpr::LocalVar{id:root_id, loc:root_loc, ..} = base.as_ref() {
                    let root_var = ctx.lookup_var_access(*root_id);
                    lir.goto(JmpCond::Void, wb_end_label,0, *root_loc);
                    lir.set_var(root_var, true, *root_loc); //set root
                }
            }

            lir.label(wb_end_label, *op_loc);
        }
        HirExpr::Block(stmts, loc) => {
            lir.block_start(None, *loc);
            ctx.record_scope(lir.body_node_ind);
            lower_hir_seq(stmts, lir, ctx)?;
            lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
        }
        HirExpr::IfChain {branches,else_body,loc,} => {
            lir.block_start(None, *loc);
            ctx.record_scope(lir.body_node_ind);

            for (cond, body) in branches {
                lir.block_start(None, *loc);
                ctx.record_scope(lir.body_node_ind);

                lower_hir_expr(cond, lir, ctx)?;
                lir.to_block_end(JmpCond::False, 0, None,0,*loc).map_err(|e| HirError::from_lir(*loc, e))?;
                lower_hir_seq(body, lir, ctx)?;
                lir.to_block_end(JmpCond::None, 1, None,0, *loc).map_err(|e| HirError::from_lir(*loc, e))?;
                lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
            }

            if let Some(else_stmts) = else_body {
                lower_hir_seq(else_stmts, lir, ctx)?;
            } else {
                lir.result_void();
            }

            lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
        }
        HirExpr::Loop { body, step, loc } => {
            lir.block_start(None, *loc);
            ctx.record_scope(lir.body_node_ind);

            let r_val = lir.alloc_temp();
            lir.result_void();
            lir.set_var(r_val, true, *loc);
            lir.block_start(Some("loop"), *loc);
            ctx.record_scope(lir.body_node_ind);
            lir.block_start(Some("continue"), *loc);
            ctx.record_scope(lir.body_node_ind);

            lir.result_void();
            lower_hir_seq(body, lir, ctx)?;
            lir.set_var(r_val, true, *loc);

            lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;

            if let Some(step_stmts) = step {
                lower_hir_seq(step_stmts, lir, ctx)?;
            }

            lir.to_block_start(JmpCond::None, 0, None,0, *loc).map_err(|e| HirError::from_lir(*loc, e))?;

            lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;

            lir.get_var(r_val, true, *loc);

            lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
        }
        HirExpr::Break(loc) => {
            match lir.to_block_end(JmpCond::None, 0, Some("loop"),0, *loc) {
                Ok(_) => {}
                Err(LirError::BlockLabelNotFound(..)) => {
                    return Err(HirError::new(*loc, HirErrorType::BreakNotInLoop))
                }
                Err(e) => {
                    return Err(HirError::from_lir(*loc, e));
                }
            }
        }
        HirExpr::Continue(loc) => {
            match lir.to_block_end(JmpCond::None, 0,Some("continue"), 0, *loc) {
                Ok(_) => {}
                Err(LirError::BlockLabelNotFound(..)) => {
                    return Err(HirError::new(*loc, HirErrorType::ContinueNotInLoop))
                }
                Err(e) => {
                    return Err(HirError::from_lir(*loc, e));
                }
            }
        }
        HirExpr::Return(val, loc) => {
            if let Some(v) = val {
                lower_hir_expr(v, lir, ctx)?;
            } else {
                lir.result_void();
            }

            match lir.to_block_end(JmpCond::None, 0,Some("func"), 0, *loc) {
                Ok(_) => {}
                Err(LirError::BlockLabelNotFound(..)) => {
                    return Err(HirError::new(*loc, HirErrorType::ReturnNotInFunc))
                }
                Err(e) => {
                    return Err(HirError::from_lir(*loc, e));
                }
            }
        }
        HirExpr::Label(id, _, loc) => {
            lir.label(id.0, *loc);
        }
        HirExpr::Goto(id, loc) => {
            lir.goto(JmpCond::None, id.0,0, *loc);
        }
        HirExpr::Func {var_id,name,params,variadic,body,loc,} => {
            let func_ind = lir.funcs.len();
            let resolved_func = &ctx.resolution.funcs[func_ind];

            // let in_params: Vec<(&'a str, bool)> = params.iter().enumerate().map(|(i, &(_, pname))| {
            //     // let is_ref = resolved_func.param_is_ref.get(i).copied().unwrap_or(false);
            //     let is_ref=false;
            //     (pname, is_ref)
            // }).collect();
            let in_params: Vec<&'a str> = params.iter().map(|&(_, pname)|pname).collect();
            // let captures: Vec<LirCapture<'a>> = resolved_func.capture_vars.iter()
            //     .zip(resolved_func.captures.iter())
            //             .map(|(&cap_var_id, cap)| LirCapture {
            //         var: ctx.var_access[&cap_var_id],
            //         stack_ind: 0,
            //         is_ref: cap.is_ref,
            //     }
            // ).collect();

            let has_env=resolved_func.has_env;

            let actual_func_ind = lir.func_start(in_params,
                // captures
                has_env
                , *variadic, *name, *loc)
                .map_err(|e| HirError::from_lir(*loc, e))?;

            debug_assert_eq!(actual_func_ind, func_ind);
            ctx.record_scope(lir.body_node_ind) ;

            //
            lir.block_start(Some("func"), *loc);
            ctx.record_scope(lir.body_node_ind);
            let mut prev_bindings: Vec<(VarId, Option<LirAccessVar<'a>>)> = Vec::new();

            // for (capture_ind, &capture_var_id) in resolved_func.capture_vars.iter().enumerate() {
            //     let capture_access_var=LirAccessVar::Capture {func_ind,capture_ind,};
            //     let prev = ctx.var_access.insert(capture_var_id,capture_access_var);
            //     prev_bindings.push((capture_var_id, prev));
            // }

            let non_var_len = if *variadic && !params.is_empty() {params.len() - 1} else {params.len()};

            for (param_ind, &(param_var_id, _)) in params[..non_var_len].iter().enumerate() {
                let param_access=LirAccessVar::Param {func_ind,param_ind,};

                //
                let binding = match ctx.resolution.vars[&param_var_id].storage {
                    // VarStorage::Env { owner_node, slot_ind } => {
                    //     let env_access = LirAccessVar::Env { owner_node, slot_ind };
                    //     lir.get_var(param_access, false, *loc);
                    //     lir.set_var(env_access, false, *loc);
                    //     env_access
                    // }
                    VarStorage::Env { owner_scope, slot_ind } => {
                        let env_access = LirAccessVar::Env {
                            owner_node: ctx.scope_to_lir_node[&owner_scope],
                            slot_ind,
                        };
                        lir.get_var(param_access, false, *loc);
                        lir.set_var(env_access, false, *loc);
                        env_access
                    }
                    _ => param_access,
                };

                //
                // let prev = ctx.var_access.insert(param_var_id,param_access_var);
                let prev = ctx.var_access.insert(param_var_id,binding);
                prev_bindings.push((param_var_id, prev));
            }

            if *variadic {
                if let Some(&(vararg_pid, _)) = params.last() {
                    // let is_ref = ctx.var_is_ref(vararg_pid);
                    lir.result_vararg();
                    // let access = lir.decl_local(is_ref,*loc);

                    let access = ctx.bind_var(vararg_pid, lir, *loc);

                    lir.set_var(access, false, *loc);
                    let prev = ctx.var_access.insert(vararg_pid, access);
                    prev_bindings.push((vararg_pid, prev));
                }
            }

            lower_hir_seq(body, lir, ctx)?;

            for (vid, prev) in prev_bindings.into_iter().rev() {
                if let Some(old) = prev {
                    ctx.var_access.insert(vid, old);
                } else {
                    ctx.var_access.remove(&vid);
                }
            }

            lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
            lir.func_end().map_err(|e| HirError::from_lir(*loc, e))?;

            if let Some(id) = var_id {
                let access = if let Some(&existing) = ctx.var_access.get(id) {
                    existing
                } else {
                    // let is_ref = ctx.var_is_ref(*id);
                    // let access = lir.decl_local(is_ref,*loc);
                    // debug_assert_eq!(
                    //     access,
                    //     match ctx.resolution.vars[&id].storage {
                    //         VarStorage::Local { node_ind, local_ind } => LirAccessVar::Local {
                    //             node_ind, //: ctx.scope_to_lir_node[node_ind],
                    //             local_ind,
                    //         },
                    //         other => panic!("expected Local storage for {:?}, got {:?}", id, other),
                    //     },
                    //     "node_ind/local_ind mismatch for {:?}",
                    //     id,
                    // );
                    // // ctx.scope_to_lir_node.push(lir.body_node_ind);
                    // ctx.var_access.insert(*id, access);
                    // access

                    ctx.bind_var(*id, lir, *loc)
                };

                lir.set_var(access, false, *loc);
            }
        }
        HirExpr::ToString(inner, loc) => {
            lir.block_start(None, *loc);
            lower_hir_expr(inner, lir, ctx)?;
            lir.block_start(None, *loc);
            lir.to_block_end(JmpCond::Undefined, 0, None,0, *loc).map_err(|e| HirError::from_lir(*loc, e))?;
            lir.stack_param_push(*loc);
            lir.call_method("string", 1, false, *loc);
            lir.to_block_end(JmpCond::None, 1,None,0, *loc).map_err(|e| HirError::from_lir(*loc, e))?;
            lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
            lir.result_string("undefined", *loc);
            lir.block_end().map_err(|e| HirError::from_lir(*loc, e))?;
        }
    }

    Ok(())
}

