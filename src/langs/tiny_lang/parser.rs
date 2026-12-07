use super::error::CompileError;
use crate::build::Loc;
use crate::primitive_types::{FloatVal, IntVal};
use std::path::Path;

use super::scanner::*;

#[derive(Debug, Clone)]
pub(super) enum Expr<'t> {
    Int(IntVal, Loc),
    Float(FloatVal, Loc),
    Str(String, Loc),
    Var(&'t str, Loc),
    Decl(Vec<(&'t str, Option<Expr<'t>>, Loc)>, Loc),
    Assign(&'t str, Box<Expr<'t>>, Loc),
    Call {
        name: &'t str,
        args: Vec<Expr<'t>>,
        loc: Loc,
    },
    CallExpr {
        callee: Box<Expr<'t>>,
        args: Vec<Expr<'t>>,
        loc: Loc,
    },
    Block(Vec<Expr<'t>>, Loc),
    If {
        cond: Box<Expr<'t>>,
        then_b: Box<Expr<'t>>,
        else_b: Option<Box<Expr<'t>>>,
        loc: Loc,
    },
    While {
        cond: Box<Expr<'t>>,
        body: Box<Expr<'t>>,
        loc: Loc,
    },
    Fn {
        name: Option<&'t str>,
        params: Vec<Expr<'t>>,
        body: Box<Expr<'t>>,
        loc: Loc,
    },
    Return(Option<Box<Expr<'t>>>, Loc),
    Break(Loc),
    Continue(Loc),
}

impl<'t> Expr<'t> {
    pub fn loc(&self) -> Loc {
        match self {
            Expr::Int(_, l)
            | Expr::Float(_, l)
            | Expr::Str(_, l)
            | Expr::Var(_, l)
            | Expr::Decl(_, l)
            | Expr::Assign(_, _, l)
            | Expr::Call { loc: l, .. }
            | Expr::CallExpr { loc: l, .. }
            | Expr::Block(_, l)
            | Expr::If { loc: l, .. }
            | Expr::While { loc: l, .. }
            | Expr::Fn { loc: l, .. }
            | Expr::Return(_, l)
            | Expr::Break(l)
            | Expr::Continue(l) => *l,
        }
    }
}

pub(super) fn parse_root<'p, 't>(
    src: &'t str,
    path: Option<&'p Path>,
) -> Result<Vec<Expr<'t>>, CompileError<'p, 't>> {
    let mut s = Scanner::new(src, path);
    parse_block(&mut s, false)
}

fn parse_block<'p, 't>(
    s: &mut Scanner<'p, 't>,
    in_braces: bool,
) -> Result<Vec<Expr<'t>>, CompileError<'p, 't>> {
    let open_loc = s.loc();
    let mut exprs = Vec::new();
    loop {
        s.skip_ws(true);
        match s.peek() {
            None if in_braces => return s.err(open_loc, "unclosed '{'"),
            None => return Ok(exprs),
            Some('}') if in_braces => {
                s.bump();
                return Ok(exprs);
            }
            Some('}') => return s.err(s.loc(), "unexpected '}'"),
            _ => {}
        }
        exprs.push(parse_stmt(s)?);
        let saw_sep = s.skip_ws(true);
        if !saw_sep && !matches!(s.peek(), None | Some('}')) {
            return s.err(s.loc(), "expected newline or ';'");
        }
    }
}

fn parse_braced<'p, 't>(s: &mut Scanner<'p, 't>) -> Result<Expr<'t>, CompileError<'p, 't>> {
    s.skip_ws(true);
    let loc = s.loc();
    if !s.eat('{') {
        return s.err(loc, "expected '{'");
    }
    Ok(Expr::Block(parse_block(s, true)?, loc))
}

fn parse_args<'p, 't>(s: &mut Scanner<'p, 't>) -> Result<Vec<Expr<'t>>, CompileError<'p, 't>> {
    let open_loc = s.loc();
    if !s.eat('(') {
        return s.err(open_loc, "expected '('");
    }
    let mut args = Vec::new();
    loop {
        s.skip_ws(true);
        if s.eat(')') {
            return Ok(args);
        }
        if s.peek().is_none() {
            return s.err(open_loc, "unclosed '('");
        }
        args.push(parse_expr(s)?);
        s.skip_ws(true);
        if !s.eat(',') && s.peek() != Some(')') {
            return s.err(s.loc(), "expected ',' or ')'");
        }
    }
}

fn parse_stmt<'p, 't>(s: &mut Scanner<'p, 't>) -> Result<Expr<'t>, CompileError<'p, 't>> {
    let save = *s;
    if let Some((kw, loc)) = s.take_ident() {
        match kw {
            "var" => {
                let mut decls = Vec::new();
                loop {
                    s.skip_ws(false);
                    let Some((name, nloc)) = s.take_ident() else {
                        return s.err(s.loc(), "expected variable name");
                    };
                    s.skip_ws(false);
                    let init = if s.eat('=') {
                        s.skip_ws(false);
                        Some(parse_expr(s)?)
                    } else {
                        None
                    };
                    decls.push((name, init, nloc));
                    s.skip_ws(false);
                    if !s.eat(',') {
                        break;
                    }
                }
                return Ok(Expr::Decl(decls, loc));
            }
            "return" => {
                let saw_sep = s.skip_ws(true);
                let val = if saw_sep || matches!(s.peek(), None | Some('}')) {
                    None
                } else {
                    Some(Box::new(parse_expr(s)?))
                };
                return Ok(Expr::Return(val, loc));
            }
            "break" => return Ok(Expr::Break(loc)),
            "continue" => return Ok(Expr::Continue(loc)),
            _ => {
                s.skip_ws(false);
                if s.eat('=') {
                    s.skip_ws(false);
                    return Ok(Expr::Assign(kw, Box::new(parse_expr(s)?), loc));
                }
            }
        }
    }
    *s = save;
    parse_expr(s)
}

fn parse_expr<'p, 't>(s: &mut Scanner<'p, 't>) -> Result<Expr<'t>, CompileError<'p, 't>> {
    let mut expr = parse_primary(s)?;
    loop {
        s.skip_ws(false);
        if s.peek() != Some('(') {
            break;
        }
        let loc = s.loc();
        expr = Expr::CallExpr {
            callee: Box::new(expr),
            args: parse_args(s)?,
            loc,
        };
    }
    Ok(expr)
}

fn parse_primary<'p, 't>(s: &mut Scanner<'p, 't>) -> Result<Expr<'t>, CompileError<'p, 't>> {
    s.skip_ws(false);
    let loc = s.loc();
    let Some(c) = s.peek() else {
        return s.err(loc, "unexpected end of input");
    };

    if c == '{' {
        return parse_braced(s);
    }
    if c == '"' {
        s.bump();
        let mut out = String::new();
        while let Some(ch) = s.bump() {
            if ch == '"' {
                return Ok(Expr::Str(out, loc));
            }
            if ch == '\\' {
                match s.bump() {
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('\\') => out.push('\\'),
                    Some('"') => out.push('"'),
                    Some(other) => return s.err(loc, format!("invalid escape '\\{other}'")),
                    None => break,
                }
            } else {
                out.push(ch);
            }
        }
        return s.err(loc, "unterminated string");
    }
    if c.is_ascii_digit()
        || (c == '-' && s.src[s.byte_pos + 1..].starts_with(|n: char| n.is_ascii_digit()))
    {
        let start = s.byte_pos;
        let mut is_float = false;
        s.bump();
        while let Some(ch) = s.peek() {
            if ch.is_ascii_digit() {
                s.bump();
            } else if ch == '.' && !is_float {
                is_float = true;
                s.bump();
            } else {
                break;
            }
        }
        let slice = &s.src[start..s.byte_pos];
        return if is_float {
            slice
                .parse::<FloatVal>()
                .map(|v| Expr::Float(v, loc))
                .map_err(|_| CompileError::syntax(s.src, s.path, loc, "invalid float"))
        } else {
            slice
                .parse::<IntVal>()
                .map(|v| Expr::Int(v, loc))
                .map_err(|_| CompileError::syntax(s.src, s.path, loc, "invalid int"))
        };
    }

    let Some((sym, loc)) = s.take_ident() else {
        return s.err(loc, format!("unexpected character '{c}'"));
    };
    match sym {
        "if" => parse_if(s, loc),
        "while" => {
            let cond = parse_expr(s)?;
            let body = parse_braced(s)?;
            Ok(Expr::While {
                cond: Box::new(cond),
                body: Box::new(body),
                loc,
            })
        }
        "fn" => {
            s.skip_ws(false);
            let name = s.take_ident().map(|(n, _)| n);
            s.skip_ws(false);
            let params = parse_args(s)?;
            let body = parse_braced(s)?;
            Ok(Expr::Fn {
                name,
                params,
                body: Box::new(body),
                loc,
            })
        }
        _ => {
            s.skip_ws(false);
            if s.peek() == Some('(') {
                Ok(Expr::Call {
                    name: sym,
                    args: parse_args(s)?,
                    loc,
                })
            } else {
                Ok(Expr::Var(sym, loc))
            }
        }
    }
}

fn parse_if<'p, 't>(s: &mut Scanner<'p, 't>, loc: Loc) -> Result<Expr<'t>, CompileError<'p, 't>> {
    let cond = parse_expr(s)?;
    let then_b = parse_braced(s)?;
    let save = *s;
    s.skip_ws(true);
    let else_b = match s.take_ident() {
        Some(("elif", eloc)) => Some(Box::new(parse_if(s, eloc)?)),
        Some(("else", _)) => Some(Box::new(parse_braced(s)?)),
        _ => {
            *s = save;
            None
        }
    };
    Ok(Expr::If {
        cond: Box::new(cond),
        then_b: Box::new(then_b),
        else_b,
        loc,
    })
}
