use std::path::Path;
use crate::build::Loc;
use crate::compiler::ast::{FormatArg, AstExpr};
use super::error::CompileError;
use super::tokeniser::{Token, TokenType};

pub(super) fn parse_root<'p, 't, 'a>(
    tokens: &'a [Token<'t>],
    src: &'t str,
    path: Option<&'p Path>,
) -> Result<Vec<AstExpr<'a>>, CompileError<'p, 't>>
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


    fn parse_block_stmts(&mut self, in_braces: bool) -> Result<Vec<AstExpr<'a>>, CompileError<'p, 't>> {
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

    fn parse_braced_stmts(&mut self) -> Result<(Vec<AstExpr<'a>>, Loc), CompileError<'p, 't>> {
        self.skip_seps();
        let loc = self.cur_loc();
        if !self.eat(&TokenType::LBrace) {
            return self.err(loc, "expected '{'");
        }
        Ok((self.parse_block_stmts(true)?, loc))
    }

    fn parse_args(&mut self) -> Result<Vec<AstExpr<'a>>, CompileError<'p, 't>> {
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


    fn parse_expr(&mut self) -> Result<AstExpr<'a>, CompileError<'p, 't>> {
        let mut expr = self.parse_primary()?;
        while matches!(self.peek().map(|t| &t.kind), Some(TokenType::LParen)) {
            let loc = self.cur_loc();
            expr = AstExpr::CallVal {
                callee: Box::new(expr),
                args: self.parse_args()?,
                loc,
            };
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<AstExpr<'a>, CompileError<'p, 't>> {
        let Some(tok) = self.peek() else {
            return self.err(self.cur_loc(), "unexpected end of input");
        };
        let loc = tok.loc;

        match &tok.kind {
            TokenType::LBrace => {
                let (stmts, bloc) = self.parse_braced_stmts()?;
                Ok(AstExpr::Block(stmts, bloc))
            }
            TokenType::Int(v) => {
                let v = *v;
                self.bump();
                Ok(AstExpr::Int(v, loc))
            }
            TokenType::Float(v) => {
                let v = *v;
                self.bump();
                Ok(AstExpr::Float(v, loc))
            }
            TokenType::String(s) => {
                let s = s.as_str();
                self.bump();
                Ok(AstExpr::String(s, loc))
            }
            TokenType::Ident("if") => {
                self.bump();
                self.parse_if(loc)
            }
            TokenType::Ident("while") => {
                self.bump();
                let cond = self.parse_expr()?;
                let (body, _) = self.parse_braced_stmts()?;
                Ok(AstExpr::While {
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
                Ok(AstExpr::Func {
                    name,
                    params,
                    variadic,
                    body,
                    loc,
                })
            }

            TokenType::Ident("true") => { self.bump(); Ok(AstExpr::Bool(true, loc)) }
            TokenType::Ident("false") => { self.bump(); Ok(AstExpr::Bool(false, loc)) }
            TokenType::Ident("nil") => { self.bump(); Ok(AstExpr::Nil(loc)) }
            TokenType::Ident("void") => { self.bump(); Ok(AstExpr::Void(loc)) }
            TokenType::Ident(sym) => {
                let sym = *sym;
                self.bump();
                if matches!(self.peek().map(|t| &t.kind), Some(TokenType::LParen)) {
                    let args = self.parse_args()?;
                    self.build_call(sym, args, loc)
                } else {
                    Ok(AstExpr::Var(sym, loc))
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

    fn ast_loc(expr: &AstExpr<'_>) -> Loc {
        match expr {
            AstExpr::Nil(l)
            | AstExpr::Void(l)
            | AstExpr::Bool(_, l)
            | AstExpr::Int(_, l)
            | AstExpr::Float(_, l)
            | AstExpr::String(_, l)
            | AstExpr::Var(_, l)
            | AstExpr::Include(_, l)
            | AstExpr::Block(_, l)
            | AstExpr::Break(l)
            | AstExpr::Continue(l)
            | AstExpr::Return(_, l)
            | AstExpr::Label(_, l)
            | AstExpr::Goto(_, l)
            | AstExpr::Array(_, l)
            | AstExpr::Dict(_, l) => *l,
            AstExpr::Unary { loc, .. }
            | AstExpr::Binary { loc, .. }
            | AstExpr::ShortCircuit { loc, .. }
            | AstExpr::VarDecl { loc, .. }
            | AstExpr::IfChain { loc, .. }
            | AstExpr::While { loc, .. }
            | AstExpr::Loop { loc, .. }
            | AstExpr::ForRange { loc, .. }
            | AstExpr::Func { loc, .. }
            | AstExpr::CallFunc { loc, .. }
            | AstExpr::CallVal { loc, .. }
            | AstExpr::Format { loc, .. }
            | AstExpr::Print { loc, .. } => *loc,
            AstExpr::SetVar { name_loc, .. } => *name_loc,
            AstExpr::SetChain { op_loc, .. } => *op_loc,
            AstExpr::GetChain { base, .. } => Self::ast_loc(base),
        }
    }
    fn parse_stmt_into(&mut self, out: &mut Vec<AstExpr<'a>>) -> Result<(), CompileError<'p, 't>> {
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
                        out.push(AstExpr::VarDecl { name, init, loc: nloc });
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
                    out.push(AstExpr::Return(val, loc));
                    return Ok(());
                }
                "break" => {
                    self.bump();
                    out.push(AstExpr::Break(loc));
                    return Ok(());
                }
                "continue" => {
                    self.bump();
                    out.push(AstExpr::Continue(loc));
                    return Ok(());
                }
                _ if !Self::is_reserved(kw)
                    && matches!(self.tokens.get(self.pos + 1).map(|t| &t.kind), Some(TokenType::Eq)) =>
                {
                    self.bump();
                    self.bump();
                    out.push(AstExpr::SetVar {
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
        args: Vec<AstExpr<'a>>,
        loc: Loc,
    ) -> Result<AstExpr<'a>, CompileError<'p, 't>> {
        match name {
            "include" => {
                let [AstExpr::String(p, ploc)] = args.as_slice() else {
                    return self.err(loc, r#"usage: include("path")"#);
                };
                Ok(AstExpr::Include(p, *ploc))
            }
            "and" | "or" => {
                if args.len() < 2 {
                    return self.err(loc, "and/or requires at least 2 arguments");
                }
                Ok(AstExpr::ShortCircuit {
                    is_or: name == "or",
                    terms: args,
                    loc,
                })
            }
            "print" | "println" => {
                let newline = name == "println";
                if args.is_empty() {
                    Ok(AstExpr::Print {
                        expr: Box::new(AstExpr::String("", loc)),
                        newline,
                        loc,
                    })
                } else {
                    let items = args
                        .into_iter()
                        .map(|expr| {
                            let arg_loc = Self::ast_loc(&expr);
                            FormatArg::Positional { expr, loc: arg_loc, spec: Default::default(),star_prec:None }
                        })
                        .collect();
                    Ok(AstExpr::Print {
                        expr: Box::new(AstExpr::Format {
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
            _ => Ok(AstExpr::CallFunc { name, args, loc }),
        }
    }

    fn parse_if(&mut self, loc: Loc) -> Result<AstExpr<'a>, CompileError<'p, 't>> {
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

        Ok(AstExpr::IfChain {
            branches,
            else_body,
            loc,
        })
    }

}
