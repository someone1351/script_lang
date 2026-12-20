use std::path::Path;
use crate::build::Loc;
use crate::compiler::hir::{FormatArg, HirExpr};
use super::error::CompileError;
use super::tokeniser::{Token, TokenType};

pub(super) fn parse_root<'p, 't, 'a>(
    tokens: &'a [Token<'t>],
    src: &'t str,
    path: Option<&'p Path>,
) -> Result<Vec<HirExpr<'a>>, CompileError<'p, 't>>
where
    't: 'a,
{
    let mut p = Parser {
        tokens,
        pos: 0,
        last_loc: tokens.first().map(|t| t.loc).unwrap_or_else(Loc::one),
        src,
        path,
    };
    p.parse_block_stmts(false)
}

struct Parser<'p, 't, 'a> {
    tokens: &'a [Token<'t>],
    pos: usize,
    last_loc: Loc,
    src: &'t str,
    path: Option<&'p Path>,
}

impl<'p, 't, 'a> Parser<'p, 't, 'a>
where
    't: 'a,
{
    fn err<T>(&self, loc: Loc, msg: impl Into<String>) -> Result<T, CompileError<'p, 't>> {
        Err(CompileError::syntax(self.src, self.path, loc, msg))
    }

    fn cur_loc(&self) -> Loc {
        self.tokens.get(self.pos).map(|t| t.loc).unwrap_or(self.last_loc)
    }

    fn peek(&self) -> Option<&'a Token<'t>> {
        self.tokens.get(self.pos)
    }

    fn bump(&mut self) -> Option<&'a Token<'t>> {
        let tok = self.tokens.get(self.pos)?;
        self.last_loc = tok.loc;
        self.pos += 1;
        Some(tok)
    }

    fn skip_seps(&mut self) -> bool {
        let mut ate = false;
        while matches!(self.peek().map(|t| &t.kind), Some(TokenType::Sep)) {
            self.bump();
            ate = true;
        }
        ate
    }

    fn eat(&mut self, kind: &TokenType<'_>) -> bool {
        if self.peek().map(|t| &t.kind) == Some(kind) {
            self.bump();
            true
        } else {
            false
        }
    }


    fn parse_block_stmts(&mut self, in_braces: bool) -> Result<Vec<HirExpr<'a>>, CompileError<'p, 't>> {
        let open_loc = self.cur_loc();
        let mut exprs = Vec::new();
        loop {
            self.skip_seps();
            match self.peek().map(|t| &t.kind) {
                None if in_braces => return self.err(open_loc, "unclosed '{'"),
                None => return Ok(exprs),
                Some(TokenType::RBrace) if in_braces => {
                    self.bump();
                    return Ok(exprs);
                }
                Some(TokenType::RBrace) => return self.err(self.cur_loc(), "unexpected '}'"),
                _ => {}
            }
            self.parse_stmt_into(&mut exprs)?;
            let saw_sep = self.skip_seps();
            if !saw_sep && !matches!(self.peek().map(|t| &t.kind), None | Some(TokenType::RBrace)) {
                return self.err(self.cur_loc(), "expected newline or ';'");
            }
        }
    }

    fn parse_braced_stmts(&mut self) -> Result<(Vec<HirExpr<'a>>, Loc), CompileError<'p, 't>> {
        self.skip_seps();
        let loc = self.cur_loc();
        if !self.eat(&TokenType::LBrace) {
            return self.err(loc, "expected '{'");
        }
        Ok((self.parse_block_stmts(true)?, loc))
    }

    fn parse_args(&mut self) -> Result<Vec<HirExpr<'a>>, CompileError<'p, 't>> {
        let open_loc = self.cur_loc();
        if !self.eat(&TokenType::LParen) {
            return self.err(open_loc, "expected '('");
        }
        let mut args = Vec::new();
        loop {
            self.skip_seps();
            if self.eat(&TokenType::RParen) {
                return Ok(args);
            }
            if self.peek().is_none() {
                return self.err(open_loc, "unclosed '('");
            }
            args.push(self.parse_expr()?);
            self.skip_seps();
            if !self.eat(&TokenType::Comma) && !matches!(self.peek().map(|t| &t.kind), Some(TokenType::RParen)) {
                return self.err(self.cur_loc(), "expected ',' or ')'");
            }
        }
    }


    fn parse_expr(&mut self) -> Result<HirExpr<'a>, CompileError<'p, 't>> {
        let mut expr = self.parse_primary()?;
        while matches!(self.peek().map(|t| &t.kind), Some(TokenType::LParen)) {
            let loc = self.cur_loc();
            expr = HirExpr::CallVal {
                callee: Box::new(expr),
                args: self.parse_args()?,
                loc,
            };
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<HirExpr<'a>, CompileError<'p, 't>> {
        let Some(tok) = self.peek() else {
            return self.err(self.cur_loc(), "unexpected end of input");
        };
        let loc = tok.loc;

        match &tok.kind {
            TokenType::LBrace => {
                let (stmts, bloc) = self.parse_braced_stmts()?;
                Ok(HirExpr::Block(stmts, bloc))
            }
            TokenType::Int(v) => {
                let v = *v;
                self.bump();
                Ok(HirExpr::Int(v, loc))
            }
            TokenType::Float(v) => {
                let v = *v;
                self.bump();
                Ok(HirExpr::Float(v, loc))
            }
            TokenType::String(s) => {
                let s = s.as_str();
                self.bump();
                Ok(HirExpr::String(s, loc))
            }
            TokenType::Ident("if") => {
                self.bump();
                self.parse_if(loc)
            }
            TokenType::Ident("while") => {
                self.bump();
                let cond = self.parse_expr()?;
                let (body, _) = self.parse_braced_stmts()?;
                Ok(HirExpr::While {
                    cond: Box::new(cond),
                    body,
                    loc,
                })
            }
            TokenType::Ident("fn") => {
                self.bump();
                let name = self.take_ident().map(|(n, _)| n);
                let (params, variadic) = self.parse_fn_params()?;
                let (body, _) = self.parse_braced_stmts()?;
                Ok(HirExpr::Func {
                    name,
                    params,
                    variadic,
                    body,
                    loc,
                })
            }

            TokenType::Ident("true") => { self.bump(); Ok(HirExpr::Bool(true, loc)) }
            TokenType::Ident("false") => { self.bump(); Ok(HirExpr::Bool(false, loc)) }
            TokenType::Ident("nil") => { self.bump(); Ok(HirExpr::Nil(loc)) }
            TokenType::Ident("void") => { self.bump(); Ok(HirExpr::Void(loc)) }
            TokenType::Ident(sym) => {
                let sym = *sym;
                self.bump();
                if matches!(self.peek().map(|t| &t.kind), Some(TokenType::LParen)) {
                    let args = self.parse_args()?;
                    self.build_call(sym, args, loc)
                } else {
                    Ok(HirExpr::Var(sym, loc))
                }
            }
            other => self.err(loc, format!("unexpected token {:?}", other)),
        }
    }

    fn is_reserved(name: &str) -> bool {
        matches!(
            name,
            "var" | "fn" | "if" | "elif" | "else" | "while"

                | "return" | "break" | "continue"
                | "true" | "false" | "nil" | "void"
        )
    }

    fn take_ident(&mut self) -> Option<(&'t str, Loc)> {
        if let Some(Token { kind: TokenType::Ident(name), loc }) = self.peek() {
            if !Self::is_reserved(name) {
                let res = (*name, *loc);
                self.bump();
                return Some(res);
            }
        }
        None
    }

    fn hir_loc(expr: &HirExpr<'_>) -> Loc {
        match expr {
            HirExpr::Nil(l)
            | HirExpr::Void(l)
            | HirExpr::Bool(_, l)
            | HirExpr::Int(_, l)
            | HirExpr::Float(_, l)
            | HirExpr::String(_, l)
            | HirExpr::Var(_, l)
            | HirExpr::Include(_, l)
            | HirExpr::Block(_, l)
            | HirExpr::Break(l)
            | HirExpr::Continue(l)
            | HirExpr::Return(_, l)
            | HirExpr::Label(_, l)
            | HirExpr::Goto(_, l)
            | HirExpr::Array(_, l)
            | HirExpr::Dict(_, l) => *l,
            HirExpr::Unary { loc, .. }
            | HirExpr::Binary { loc, .. }
            | HirExpr::ShortCircuit { loc, .. }
            | HirExpr::VarDecl { loc, .. }
            | HirExpr::IfChain { loc, .. }
            | HirExpr::While { loc, .. }
            | HirExpr::Loop { loc, .. }
            | HirExpr::ForRange { loc, .. }
            | HirExpr::Func { loc, .. }
            | HirExpr::CallFunc { loc, .. }
            | HirExpr::CallVal { loc, .. }
            | HirExpr::Format { loc, .. }
            | HirExpr::Print { loc, .. } => *loc,
            HirExpr::SetVar { name_loc, .. } => *name_loc,
            HirExpr::SetChain { op_loc, .. } => *op_loc,
            HirExpr::GetChain { base, .. } => Self::hir_loc(base),
        }
    }
    fn parse_stmt_into(&mut self, out: &mut Vec<HirExpr<'a>>) -> Result<(), CompileError<'p, 't>> {
        if let Some(Token { kind: TokenType::Ident(kw), loc }) = self.peek() {
            let (kw, loc) = (*kw, *loc);
            match kw {
                "var" => {
                    self.bump();
                    loop {
                        let Some((name, nloc)) = self.take_ident() else {
                            return self.err(self.cur_loc(), "expected variable name");
                        };
                        let init = if self.eat(&TokenType::Eq) {
                            Some(Box::new(self.parse_expr()?))
                        } else {
                            None
                        };
                        out.push(HirExpr::VarDecl { name, init, loc: nloc });
                        if !self.eat(&TokenType::Comma) {
                            break;
                        }
                    }
                    return Ok(());
                }
                "return" => {
                    self.bump();
                    let val = if matches!(self.peek().map(|t| &t.kind), None | Some(TokenType::Sep | TokenType::RBrace)) {
                        None
                    } else {
                        Some(Box::new(self.parse_expr()?))
                    };
                    out.push(HirExpr::Return(val, loc));
                    return Ok(());
                }
                "break" => {
                    self.bump();
                    out.push(HirExpr::Break(loc));
                    return Ok(());
                }
                "continue" => {
                    self.bump();
                    out.push(HirExpr::Continue(loc));
                    return Ok(());
                }
                _ if !Self::is_reserved(kw)
                    && matches!(self.tokens.get(self.pos + 1).map(|t| &t.kind), Some(TokenType::Eq)) =>
                {
                    self.bump();
                    self.bump();
                    out.push(HirExpr::SetVar {
                        name: kw,
                        compound_op: None,
                        rhs: Box::new(self.parse_expr()?),
                        name_loc: loc,
                        op_loc: loc,
                    });
                    return Ok(());
                }
                _ => {}
            }
        }
        out.push(self.parse_expr()?);
        Ok(())
    }

    fn parse_fn_params(&mut self) -> Result<(Vec<&'t str>, bool), CompileError<'p, 't>> {
        let open_loc = self.cur_loc();
        if !self.eat(&TokenType::LParen) {
            return self.err(open_loc, "expected '('");
        }
        let mut params = Vec::new();
        let mut variadic = false;
        loop {
            self.skip_seps();
            if self.eat(&TokenType::RParen) {
                return Ok((params, variadic));
            }
            if self.peek().is_none() {
                return self.err(open_loc, "unclosed '('");
            }
            let ploc = self.cur_loc();
            if variadic {
                return self.err(ploc, "variadic parameter must be last");
            }
            let Some((sym, _)) = self.take_ident() else {
                return self.err(ploc, "expected parameter name");
            };
            params.push(sym);
            if self.eat(&TokenType::Variadic) {
                variadic = true;
            }
            self.skip_seps();
            if !self.eat(&TokenType::Comma) && !matches!(self.peek().map(|t| &t.kind), Some(TokenType::RParen)) {
                return self.err(self.cur_loc(), "expected ',' or ')'");
            }
        }
    }

    fn build_call(
        &self,
        name: &'t str,
        args: Vec<HirExpr<'a>>,
        loc: Loc,
    ) -> Result<HirExpr<'a>, CompileError<'p, 't>> {
        match name {
            "include" => {
                let [HirExpr::String(p, ploc)] = args.as_slice() else {
                    return self.err(loc, r#"usage: include("path")"#);
                };
                Ok(HirExpr::Include(p, *ploc))
            }
            "and" | "or" => {
                if args.len() < 2 {
                    return self.err(loc, "and/or requires at least 2 arguments");
                }
                Ok(HirExpr::ShortCircuit {
                    is_or: name == "or",
                    terms: args,
                    loc,
                })
            }
            "print" | "println" => {
                let newline = name == "println";
                if args.is_empty() {
                    Ok(HirExpr::Print {
                        expr: Box::new(HirExpr::String("", loc)),
                        newline,
                        loc,
                    })
                } else {
                    let items = args
                        .into_iter()
                        .map(|expr| {
                            let arg_loc = Self::hir_loc(&expr);
                            FormatArg::Positional { expr, loc: arg_loc }
                        })
                        .collect();
                    Ok(HirExpr::Print {
                        expr: Box::new(HirExpr::Format {
                            has_prefix: false,
                            items,
                            extra_args: Vec::new(),
                            loc,
                        }),
                        newline,
                        loc,
                    })
                }
            }
            _ => Ok(HirExpr::CallFunc { name, args, loc }),
        }
    }

    fn parse_if(&mut self, loc: Loc) -> Result<HirExpr<'a>, CompileError<'p, 't>> {
        let mut branches = Vec::new();
        let first_cond = self.parse_expr()?;
        let (first_body, _) = self.parse_braced_stmts()?;
        branches.push((first_cond, first_body));

        let else_body = loop {
            let save_pos = self.pos;
            let save_loc = self.last_loc;
            self.skip_seps();
            match self.peek().map(|t| &t.kind) {
                Some(TokenType::Ident("elif")) => {
                    self.bump();
                    let cond = self.parse_expr()?;
                    let (body, _) = self.parse_braced_stmts()?;
                    branches.push((cond, body));
                }
                Some(TokenType::Ident("else")) => {
                    self.bump();
                    let (body, _) = self.parse_braced_stmts()?;
                    break Some(body);
                }
                _ => {
                    self.pos = save_pos;
                    self.last_loc = save_loc;
                    break None;
                }
            }
        };

        Ok(HirExpr::IfChain {
            branches,
            else_body,
            loc,
        })
    }

}
