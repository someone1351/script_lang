use crate::{
    build::Loc,
    langs::clike2::{
        error::CompileErrorType,
        format::format_parse,
        tokeniser2::{MyKeyword, MySymbol, Token, TokenType},
        CompileError,
    },
};

use crate::compiler::ast::*;

type PResult<'p, 't, T> = Result<T, CompileError<'p, 't>>;

pub struct Parser<'p, 't, 'a> {
    tokens: &'a [Token<'t>],
    pos: usize,
    last_loc: Loc,
    ate_eol: bool,
    src: Option<&'t str>,
    path: Option<&'p std::path::Path>,
}

impl<'p, 't, 'a> Parser<'p, 't, 'a> {
    pub fn new(
        tokens: &'a [Token<'t>],
        src: Option<&'t str>,
        path: Option<&'p std::path::Path>,
    ) -> Self {
        let last_loc = tokens.first().map(|t| t.start_loc).unwrap_or_else(Loc::one);
        Self {
            tokens,
            pos: 0,
            last_loc,
            ate_eol: false,
            src,
            path,
        }
    }

    pub fn parse_program(&mut self) -> PResult<'p, 't, Vec<AstExpr<'a>>> {
        let stmts = self.parse_stmts()?;
        self.skip_eols();
        if !self.is_eof() {
            return Err(self.unexpected());
        }
        Ok(stmts)
    }

    #[inline]
    fn skip_eols(&mut self) {
        while let Some(tok) = self.tokens.get(self.pos) {
            if matches!(tok.token_type, TokenType::Eol) {
                self.last_loc = tok.end_loc;
                self.pos += 1;
                self.ate_eol = true;
            } else {
                break;
            }
        }
    }

    #[inline]
    fn peek(&mut self) -> Option<&'a Token<'t>> {
        self.skip_eols();
        self.tokens.get(self.pos)
    }

    #[inline]
    fn peek_raw(&self) -> Option<&'a Token<'t>> {
        self.tokens.get(self.pos)
    }

    #[inline]
    fn is_eof(&mut self) -> bool {
        self.peek().is_none()
    }

    #[inline]
    fn cur_loc(&mut self) -> Loc {
        self.peek().map(|t| t.start_loc).unwrap_or(self.last_loc)
    }

    #[inline]
    fn advance(&mut self) -> Option<&'a Token<'t>> {
        self.skip_eols();
        let tok = self.tokens.get(self.pos)?;
        self.last_loc = tok.end_loc;
        self.pos += 1;
        self.ate_eol = false;
        Some(tok)
    }

    #[inline]
    fn check_symbol(&mut self, sym: MySymbol) -> bool {
        matches!(self.peek().map(|t| &t.token_type), Some(TokenType::Symbol(s)) if *s == sym)
    }

    #[inline]
    fn check_keyword(&mut self, kw: MyKeyword) -> bool {
        matches!(self.peek().map(|t| &t.token_type), Some(TokenType::Keyword(k)) if *k == kw)
    }

    #[inline]
    fn eat_symbol(&mut self, sym: MySymbol) -> Option<Loc> {
        if self.check_symbol(sym) {
            Some(self.advance().unwrap().start_loc)
        } else {
            None
        }
    }

    #[inline]
    fn eat_keyword(&mut self, kw: MyKeyword) -> Option<Loc> {
        if self.check_keyword(kw) {
            Some(self.advance().unwrap().start_loc)
        } else {
            None
        }
    }

    fn expect_symbol(&mut self, sym: MySymbol, expected: &str) -> PResult<'p, 't, Loc> {
        self.eat_symbol(sym).ok_or_else(|| self.expected(expected))
    }

    fn expect_ident(&mut self, expected: &str) -> PResult<'p, 't, (&'t str, Loc)> {
        if let Some(tok) = self.peek() {
            if let TokenType::Identifier(name) = tok.token_type {
                let loc = tok.start_loc;
                self.advance();
                return Ok((name, loc));
            }
        }
        Err(self.expected(expected))
    }

    fn err(&self, loc: Loc, error_type: CompileErrorType) -> CompileError<'p, 't> {
        CompileError {
            path: self.path,
            src: self.src,
            loc,
            error_type,
        }
    }

    fn expected(&mut self, msg: &str) -> CompileError<'p, 't> {
        let loc = self.cur_loc();
        self.err(loc, CompileErrorType::ParserExpected(msg.to_string()))
    }

    fn unexpected(&mut self) -> CompileError<'p, 't> {
        let loc = self.cur_loc();
        self.err(loc, CompileErrorType::ParserUnexpected)
    }

    fn is_end_token(&self) -> bool {
        matches!(
            self.peek_raw().map(|t| &t.token_type),
            Some(TokenType::Eol | TokenType::Symbol(MySymbol::SemiColon))
        )
    }

    fn eat_ends(&mut self) -> bool {
        let mut ate = std::mem::take(&mut self.ate_eol);
        while let Some(tok) = self.peek_raw() {
            if matches!(
                tok.token_type,
                TokenType::Eol | TokenType::Symbol(MySymbol::SemiColon)
            ) {
                self.last_loc = tok.end_loc;
                self.pos += 1;
                ate = true;
            } else {
                break;
            }
        }
        ate
    }

    fn parse_stmts(&mut self) -> PResult<'p, 't, Vec<AstExpr<'a>>> {
        let mut out = Vec::new();
        self.eat_ends();

        if self.is_eof() || self.check_symbol(MySymbol::RBrace) {
            return Ok(out);
        }

        self.ate_eol = false;
        self.parse_stmt_into(&mut out)?;

        while self.eat_ends() {
            if self.is_eof() || self.check_symbol(MySymbol::RBrace) {
                break;
            }
            self.ate_eol = false;
            self.parse_stmt_into(&mut out)?;
        }

        Ok(out)
    }

    fn parse_stmt_into(&mut self, out: &mut Vec<AstExpr<'a>>) -> PResult<'p, 't, ()> {
        while matches!(self.peek().map(|t| &t.token_type), Some(TokenType::Identifier(_))) && self.peek_next_is_colon() {
            let (name, loc) = self.expect_ident("label name")?;
            self.expect_symbol(MySymbol::Colon, "colon")?;
            out.push(AstExpr::Label(name, loc));

            if self.is_eof() || self.is_end_token() || self.check_symbol(MySymbol::RBrace) {
                return Ok(());
            }
        }

        //
        match self.peek().map(|t| &t.token_type) {
            Some(TokenType::Keyword(MyKeyword::Var)) => {
                self.parse_var_stmt(out)?;
            }
            Some(TokenType::Keyword(MyKeyword::Fn)) => out.push(self.parse_func_or_lambda(true)?),
            Some(TokenType::Keyword(MyKeyword::Break)) => {
                let loc = self.advance().unwrap().start_loc;
                out.push(AstExpr::Break(loc));
            }
            Some(TokenType::Keyword(MyKeyword::Continue)) => {
                let loc = self.advance().unwrap().start_loc;
                out.push(AstExpr::Continue(loc));
            }
            Some(TokenType::Keyword(MyKeyword::Return)) => out.push(self.parse_return()?),
            Some(TokenType::Keyword(MyKeyword::Print)) => {
                let loc = self.advance().unwrap().start_loc;
                let expr = self.parse_format()?;
                out.push(AstExpr::Print {
                    expr: Box::new(expr),
                    newline: false,
                    loc,
                });
            }
            Some(TokenType::Keyword(MyKeyword::Println)) => {
                let loc = self.advance().unwrap().start_loc;
                let expr = self.parse_format()?;
                out.push(AstExpr::Print {
                    expr: Box::new(expr),
                    newline: true,
                    loc,
                });
            }
            // Some(TokenType::Keyword(MyKeyword::Label)) => out.push(self.parse_label()?),
            // Some(TokenType::Identifier(_)) if self.peek_next_is_colon() => {
            //     out.push(self.parse_label()?);
            // }
            Some(TokenType::Keyword(MyKeyword::Goto)) => out.push(self.parse_goto()?),
            _ => out.push(self.parse_set_or_expr_stmt()?),
        }
        Ok(())
    }
    #[inline]
    fn peek_next_is_colon(&self) -> bool {
        // let mut idx = self.pos + 1;
        // while let Some(tok) = self.tokens.get(idx) {
        //     if matches!(tok.token_type, TokenType::Eol) {
        //         idx += 1;
        //     } else {
        //         return matches!(tok.token_type, TokenType::Symbol(MySymbol::Colon));
        //     }
        // }
        // false

        matches!(
            self.tokens.get(self.pos + 1).map(|t| &t.token_type),
            Some(TokenType::Symbol(MySymbol::Colon))
        )
    }

    fn parse_var_stmt(&mut self, out: &mut Vec<AstExpr<'a>>) -> PResult<'p, 't, ()> {
        self.advance();
        loop {
            let (name, loc) = self.expect_ident("identifier")?;
            let init = if self.eat_symbol(MySymbol::Set).is_some() {
                Some(Box::new(self.parse_expr()?))
            } else {
                None
            };
            out.push(AstExpr::VarDecl { name, init, loc });
            if self.eat_symbol(MySymbol::Comma).is_none() {
                break;
            }
        }
        Ok(())
    }

    fn parse_set_op(&mut self) -> Option<(Option<&'static str>, Loc)> {
        let tok = self.peek()?;
        let op = match tok.token_type {
            TokenType::Symbol(MySymbol::Set) => None,
            TokenType::Symbol(MySymbol::SetAdd) => Some("add"),
            TokenType::Symbol(MySymbol::SetSub) => Some("sub"),
            TokenType::Symbol(MySymbol::SetMul) => Some("mul"),
            TokenType::Symbol(MySymbol::SetDiv) => Some("div"),
            TokenType::Symbol(MySymbol::SetMod) => Some("mod"),
            TokenType::Symbol(MySymbol::SetBitAnd) => Some("bit_and"),
            TokenType::Symbol(MySymbol::SetBitOr) => Some("bit_or"),
            TokenType::Symbol(MySymbol::SetBitXor) => Some("bit_xor"),
            TokenType::Symbol(MySymbol::SetAnd) => Some("and"),
            TokenType::Symbol(MySymbol::SetOr) => Some("or"),
            _ => return None,
        };
        let loc = self.advance().unwrap().start_loc;
        Some((op, loc))
    }

    fn parse_set_or_expr_stmt(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let started_with_paren = self.check_symbol(MySymbol::LParen);
        let expr = self.parse_expr()?;

        if let Some((compound_op, op_loc)) = self.parse_set_op() {
            match expr {
                AstExpr::Var(name, name_loc) if !started_with_paren => {
                    let rhs = self.parse_expr()?;
                    Ok(AstExpr::SetVar {
                        name,
                        compound_op,
                        rhs: Box::new(rhs),
                        name_loc,
                        op_loc,
                    })
                }
                AstExpr::GetChain { base, chain }
                    if matches!(
                        chain.last(),
                        Some(
                            AccessStep::FieldName(_, _)
                                | AccessStep::FieldIndex(_, _)
                                | AccessStep::Index(_, _)
                        )
                    ) =>
                {
                    let rhs = self.parse_expr()?;
                    Ok(AstExpr::SetChain {
                        base,
                        chain,
                        compound_op,
                        rhs: Box::new(rhs),
                        op_loc,
                    })
                }
                _ => Err(self.err(op_loc, CompileErrorType::ParserUnexpected)),
            }
        } else {
            Ok(expr)
        }
    }


    fn parse_for(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let loc = self.advance().unwrap().start_loc;
        let (var, _) = self.expect_ident("identifier")?;
        self.eat_keyword(MyKeyword::In)
            .ok_or_else(|| self.expected("in"))?;
        let from = Box::new(self.parse_expr()?);
        let inclusive = if self.eat_symbol(MySymbol::ForInclusiveRange).is_some() {
            true
        } else if self.eat_symbol(MySymbol::ForExclusiveRange).is_some() {
            false
        } else {
            return Err(self.expected(".. or ..="));
        };
        let to = Box::new(self.parse_expr()?);
        let body = self.parse_block_stmts()?;
        Ok(AstExpr::ForRange {
            var,
            from,
            to,
            inclusive,
            body,
            loc,
        })
    }
    fn parse_while(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let loc = self.advance().unwrap().start_loc;
        let cond = Box::new(self.parse_expr()?);
        let body = self.parse_block_stmts()?;
        Ok(AstExpr::While { cond, body, loc })
    }
    fn parse_return(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let loc = self.advance().unwrap().start_loc;
        let val = if self.is_eof() || self.is_end_token() || self.check_symbol(MySymbol::RBrace) {
            None
        } else {
            Some(Box::new(self.parse_expr()?))
        };
        Ok(AstExpr::Return(val, loc))
    }
    // fn parse_label(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
    //     // self.advance();
    //     let (name, loc) = self.expect_ident("label name")?;
    //     self.expect_symbol(MySymbol::Colon, "colon")?;
    //     Ok(AstExpr::Label(name, loc))
    // }
    fn parse_goto(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        self.advance();
        let (name, loc) = self.expect_ident("label name")?;
        Ok(AstExpr::Goto(name, loc))
    }
    fn parse_func_or_lambda(&mut self, allow_name: bool) -> PResult<'p, 't, AstExpr<'a>> {
        let loc = self.advance().unwrap().start_loc;
        let name = if allow_name
            && matches!(
                self.peek().map(|t| &t.token_type),
                Some(TokenType::Identifier(_))
            )
        {
            let (n, _) = self.expect_ident("identifier")?;
            Some(n)
        } else {
            None
        };
        self.expect_symbol(MySymbol::LParen, "(")?;
        let mut params = Vec::new();
        let mut variadic = false;
        if !self.check_symbol(MySymbol::RParen) {
            let (first, _) = self.expect_ident("param")?;
            params.push(first);
            let mut had_trailing_comma = false;
            while self.eat_symbol(MySymbol::Comma).is_some() {
                if self.check_symbol(MySymbol::RParen) {
                    had_trailing_comma = true;
                    break;
                }
                let (p, _) = self.expect_ident("param")?;
                params.push(p);
            }
            if !had_trailing_comma && self.eat_symbol(MySymbol::Variadic).is_some() {
                variadic = true;
            }
        }
        self.expect_symbol(MySymbol::RParen, "closing bracket")?;
        let body = self.parse_block_stmts()?;
        Ok(AstExpr::Func {
            name,
            params,
            variadic,
            body,
            loc,
        })
    }

    fn parse_block_stmts(&mut self) -> PResult<'p, 't, Vec<AstExpr<'a>>> {
        self.expect_symbol(MySymbol::LBrace, "block")?;
        let stmts = self.parse_stmts()?;
        self.expect_symbol(MySymbol::RBrace, "closing brace")?;
        Ok(stmts)
    }
    fn parse_if(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let loc = self.advance().unwrap().start_loc;
        let mut branches = Vec::new();
        let first_cond = self.parse_expr()?;
        let first_body = self.parse_block_stmts()?;
        branches.push((first_cond, first_body));
        while self.eat_keyword(MyKeyword::Elif).is_some() {
            let cond = self.parse_expr()?;
            let body = self.parse_block_stmts()?;
            branches.push((cond, body));
        }
        let else_body = if self.eat_keyword(MyKeyword::Else).is_some() {
            Some(self.parse_block_stmts()?)
        } else {
            None
        };
        Ok(AstExpr::IfChain {
            branches,
            else_body,
            loc,
        })
    }
    fn parse_format(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let loc = if self.check_keyword(MyKeyword::Format) {
            self.advance().unwrap().start_loc
        } else {
            self.cur_loc()
        };
        self.expect_symbol(MySymbol::LParen, "(")?;
        if self.eat_symbol(MySymbol::RParen).is_some() {
            return Ok(AstExpr::String("", loc));
        }

        let mut items_out = Vec::new();
        let mut args = Vec::new();
        let has_prefix;

        if let Some(tok) = self.peek() {
            if let TokenType::String(decoded, raw) = &tok.token_type {
                let decoded = decoded.as_str();
                let raw = *raw;
                let str_loc = tok.start_loc;
                self.advance();

                has_prefix = true;
                while self.eat_symbol(MySymbol::Comma).is_some() {
                    if self.check_symbol(MySymbol::RParen) {
                        break;
                    }
                    args.push(self.parse_expr()?);
                }
                self.expect_symbol(MySymbol::RParen, "closing bracket")?;

                let mut raw_loc = str_loc;
                raw_loc.calc("\"");
                let parsed = format_parse(decoded, raw, raw_loc).map_err(|e| CompileError {
                    path: self.path,
                    src: self.src,
                    loc: e.loc,
                    error_type: CompileErrorType::Format(e.error_type),
                })?;

                let mut arg_idx = 0usize;
                for item in parsed {
                    match item {
                        FormatItem::Text(t) => items_out.push(FormatArg::Text(t)),
                        FormatItem::Placeholder(placeholder) => match placeholder {
                            FormatPlaceholder::Positional{loc:ploc,spec} => {
                                let star_prec = if spec.precision == Some(FormatPrecision::Star) && arg_idx < args.len() {
                                    let p_expr = std::mem::replace(&mut args[arg_idx], AstExpr::Nil(ploc));
                                    arg_idx += 1;
                                    Some(Box::new(p_expr))
                                } else {
                                    None
                                };
                                if arg_idx < args.len() {
                                    let expr =
                                        std::mem::replace(&mut args[arg_idx], AstExpr::Nil(ploc));
                                    items_out.push(FormatArg::Positional { expr, loc: ploc,spec,star_prec });
                                    arg_idx += 1;
                                }
                            }
                            FormatPlaceholder::Var {
                                name,
                                loc: vloc,
                                chain,
                                spec,
                            } => {
                                let star_prec = if spec.precision == Some(FormatPrecision::Star) && arg_idx < args.len() {
                                    let p_expr = std::mem::replace(&mut args[arg_idx], AstExpr::Nil(vloc));
                                    arg_idx += 1;
                                    Some(Box::new(p_expr))
                                } else {
                                    None
                                };
                                items_out.push(FormatArg::Var {
                                    name,
                                    loc: vloc,
                                    chain,
                                    spec,
                                    star_prec,
                                });
                            }
                        },
                    }
                }
                let extra_args = args.into_iter().skip(arg_idx).collect();
                return Ok(AstExpr::Format {
                    has_prefix,
                    items: items_out,
                    extra_args,
                    loc,
                });
            }
        }

        has_prefix = false;
        args.push(self.parse_expr()?);
        while self.eat_symbol(MySymbol::Comma).is_some() {
            if self.check_symbol(MySymbol::RParen) {
                break;
            }
            args.push(self.parse_expr()?);
        }
        self.expect_symbol(MySymbol::RParen, "closing bracket")?;

        Ok(AstExpr::Format {
            has_prefix,
            items: items_out,
            extra_args: args,
            loc,
        })
    }

    pub fn parse_expr(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        self.parse_or()
    }
    fn parse_or(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let loc = self.cur_loc();
        let first = self.parse_and()?;
        if !self.check_symbol(MySymbol::Or) {
            return Ok(first);
        }
        let mut terms = vec![first];
        while self.eat_symbol(MySymbol::Or).is_some() {
            terms.push(self.parse_and()?);
        }
        Ok(AstExpr::ShortCircuit {
            is_or: true,
            terms,
            loc,
        })
    }
    fn parse_and(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let loc = self.cur_loc();
        let first = self.parse_compare()?;
        if !self.check_symbol(MySymbol::And) {
            return Ok(first);
        }
        let mut terms = vec![first];
        while self.eat_symbol(MySymbol::And).is_some() {
            terms.push(self.parse_compare()?);
        }
        Ok(AstExpr::ShortCircuit {
            is_or: false,
            terms,
            loc,
        })
    }
    fn parse_compare(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let lhs = self.parse_bit_or()?;
        let op = match self.peek().map(|t| &t.token_type) {
            Some(TokenType::Symbol(MySymbol::LessThan)) => Some("lt"),
            Some(TokenType::Symbol(MySymbol::GreaterThan)) => Some("gt"),
            Some(TokenType::Symbol(MySymbol::LessThanEqual)) => Some("le"),
            Some(TokenType::Symbol(MySymbol::GreaterThanEqual)) => Some("ge"),
            Some(TokenType::Symbol(MySymbol::EqualTo)) => Some("eq"),
            Some(TokenType::Symbol(MySymbol::NotEqualTo)) => Some("ne"),
            _ => None,
        };
        if let Some(op) = op {
            let loc = self.advance().unwrap().start_loc;
            let rhs = self.parse_bit_or()?;
            return Ok(AstExpr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                loc,
            });
        }
        Ok(lhs)
    }
    fn parse_bit_or(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let mut lhs = self.parse_bit_xor()?;
        while let Some(loc) = self.eat_symbol(MySymbol::BitOr) {
            let rhs = self.parse_bit_xor()?;
            lhs = AstExpr::Binary {
                op: "bit_or",
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                loc,
            };
        }
        Ok(lhs)
    }
    fn parse_bit_xor(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let mut lhs = self.parse_bit_and()?;
        while let Some(loc) = self.eat_symbol(MySymbol::BitXor) {
            let rhs = self.parse_bit_and()?;
            lhs = AstExpr::Binary {
                op: "bit_xor",
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                loc,
            };
        }
        Ok(lhs)
    }
    fn parse_bit_and(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let mut lhs = self.parse_term()?;
        while let Some(loc) = self.eat_symbol(MySymbol::BitAnd) {
            let rhs = self.parse_term()?;
            lhs = AstExpr::Binary {
                op: "bit_and",
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                loc,
            };
        }
        Ok(lhs)
    }
    fn parse_term(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let mut lhs = self.parse_factor()?;
        loop {
            let op = match self.peek().map(|t| &t.token_type) {
                Some(TokenType::Symbol(MySymbol::Add)) => "add",
                Some(TokenType::Symbol(MySymbol::Sub)) => "sub",
                _ => break,
            };
            let loc = self.advance().unwrap().start_loc;
            let rhs = self.parse_factor()?;
            lhs = AstExpr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                loc,
            };
        }
        Ok(lhs)
    }
    fn parse_factor(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let mut lhs = self.parse_prefixes()?;
        loop {
            let op = match self.peek().map(|t| &t.token_type) {
                Some(TokenType::Symbol(MySymbol::Mul)) => "mul",
                Some(TokenType::Symbol(MySymbol::Div)) => "div",
                Some(TokenType::Symbol(MySymbol::Mod)) => "mod",
                _ => break,
            };
            let loc = self.advance().unwrap().start_loc;
            let rhs = self.parse_prefixes()?;
            lhs = AstExpr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                loc,
            };
        }
        Ok(lhs)
    }
    fn parse_prefixes(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let mut ops: Vec<Option<(&'static str, Loc)>> = Vec::new();
        loop {
            match self.peek().map(|t| &t.token_type) {
                Some(TokenType::Symbol(MySymbol::Add)) => {
                    self.advance();
                    ops.push(None);
                }
                Some(TokenType::Symbol(MySymbol::Sub)) => {
                    let loc = self.advance().unwrap().start_loc;
                    ops.push(Some(("neg", loc)));
                }
                Some(TokenType::Symbol(MySymbol::Not)) => {
                    let loc = self.advance().unwrap().start_loc;
                    ops.push(Some(("not", loc)));
                }
                Some(TokenType::Symbol(MySymbol::BitNot)) => {
                    let loc = self.advance().unwrap().start_loc;
                    ops.push(Some(("bit_not", loc)));
                }
                _ => break,
            }
        }
        let mut expr = self.parse_postfixes()?;
        for (op, loc) in ops.into_iter().rev().flatten() {
            expr = AstExpr::Unary {
                op,
                expr: Box::new(expr),
                loc,
            };
        }
        Ok(expr)
    }
    fn parse_postfixes(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let base = self.parse_val()?;
        let mut chain = Vec::new();
        loop {
            if let Some(dot_loc) = self.eat_symbol(MySymbol::Dot) {
                match self.peek() {
                    Some(tok) => match tok.token_type {
                        TokenType::Int(idx) => {
                            self.advance();
                            chain.push(AccessStep::FieldIndex(idx.into(), dot_loc));
                        }
                        TokenType::Identifier(name) => {
                            let field_loc = tok.start_loc;
                            self.advance();
                            if self.check_symbol(MySymbol::LParen) {
                                let args = self.parse_call_args()?;
                                chain.push(AccessStep::CallField(name, args, field_loc));
                            } else {
                                chain.push(AccessStep::FieldName(name, dot_loc));
                            }
                        }
                        _ => return Err(self.expected("field")),
                    },
                    None => return Err(self.expected("field")),
                }
            } else if !self.has_leading_eol() && self.check_symbol(MySymbol::LBracket) {
                let lbrack_loc = self.eat_symbol(MySymbol::LBracket).unwrap();
                let idx_expr = self.parse_expr()?;
                self.expect_symbol(MySymbol::RBracket, "closing square bracket")?;
                chain.push(AccessStep::Index(idx_expr, lbrack_loc));
            } else if !self.has_leading_eol() && self.check_symbol(MySymbol::LParen) {
                let loc = self.cur_loc();
                let args = self.parse_call_args()?;
                chain.push(AccessStep::Call(args, loc));
            } else {
                break;
            }
        }
        if chain.is_empty() {
            Ok(base)
        } else {
            Ok(AstExpr::GetChain {
                base: Box::new(base),
                chain,
            })
        }
    }
    fn parse_call_args(&mut self) -> PResult<'p, 't, Vec<AstExpr<'a>>> {
        self.expect_symbol(MySymbol::LParen, "(")?;
        let mut args = Vec::new();
        if !self.check_symbol(MySymbol::RParen) {
            args.push(self.parse_expr()?);
            while self.eat_symbol(MySymbol::Comma).is_some() {
                if self.check_symbol(MySymbol::RParen) {
                    break;
                }
                args.push(self.parse_expr()?);
            }
        }
        self.expect_symbol(MySymbol::RParen, "closing bracket")?;
        Ok(args)
    }
    fn parse_val(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let Some(tok) = self.peek() else {
            return Err(self.expected("expr"));
        };
        let loc = tok.start_loc;
        match &tok.token_type {
            &TokenType::Identifier(name) => {
                self.advance();
                if self.check_symbol(MySymbol::LParen) {
                    let args = self.parse_call_args()?;
                    Ok(AstExpr::CallFunc { name, args, loc })
                } else {
                    Ok(AstExpr::Var(name, loc))
                }
            }
            &TokenType::Int(val) => {
                self.advance();
                Ok(AstExpr::Int(val.into(), loc))
            }
            &TokenType::Float(val) => {
                self.advance();
                Ok(AstExpr::Float(val.into(), loc))
            }
            TokenType::String(val, _) => {
                let s = val.as_str();
                self.advance();
                Ok(AstExpr::String(s, loc))
            }
            TokenType::Keyword(MyKeyword::True) => {
                self.advance();
                Ok(AstExpr::Bool(true, loc))
            }
            TokenType::Keyword(MyKeyword::False) => {
                self.advance();
                Ok(AstExpr::Bool(false, loc))
            }
            TokenType::Keyword(MyKeyword::Nil) => {
                self.advance();
                Ok(AstExpr::Nil(loc))
            }
            TokenType::Keyword(MyKeyword::Void) => {
                self.advance();
                Ok(AstExpr::Void(loc))
            }
            TokenType::Keyword(MyKeyword::Include) => {
                self.advance();
                self.expect_symbol(MySymbol::LParen, "paren")?;
                let Some(str_tok) = self.peek() else {
                    return Err(self.expected("path"));
                };
                let (p, sloc) = if let TokenType::String(path, _) = &str_tok.token_type {
                    let p = path.as_str();
                    let sloc = str_tok.start_loc;
                    self.advance();
                    (p, sloc)
                } else {
                    return Err(self.expected("path"));
                };
                self.expect_symbol(MySymbol::RParen, "closing paren")?;
                Ok(AstExpr::Include(p, sloc))
            }

            TokenType::Keyword(MyKeyword::If) => self.parse_if(),
            TokenType::Keyword(MyKeyword::For) => self.parse_for(),
            TokenType::Keyword(MyKeyword::While) => self.parse_while(),
            TokenType::Keyword(MyKeyword::Format) => self.parse_format(),
            TokenType::Keyword(MyKeyword::Fn) => self.parse_func_or_lambda(false),
            TokenType::Symbol(MySymbol::LBracket) => self.parse_array(),
            TokenType::Symbol(MySymbol::LBrace) => {
                if self.looks_like_dict() {
                    self.parse_dict()
                } else {
                    let stmts = self.parse_block_stmts()?;
                    Ok(AstExpr::Block(stmts, loc))
                }
            }
            TokenType::Symbol(MySymbol::LParen) => {
                self.advance();
                let expr = self.parse_expr()?;
                self.expect_symbol(MySymbol::RParen, ")")?;
                Ok(expr)
            }
            _ => Err(self.expected("expr")),
        }
    }
    fn parse_array(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let loc = self.expect_symbol(MySymbol::LBracket, "[")?;
        let mut elems = Vec::new();
        if !self.check_symbol(MySymbol::RBracket) {
            elems.push(self.parse_expr()?);
            while self.eat_symbol(MySymbol::Comma).is_some() {
                if self.check_symbol(MySymbol::RBracket) {
                    break;
                }
                elems.push(self.parse_expr()?);
            }
        }
        self.expect_symbol(MySymbol::RBracket, "closing square bracket")?;
        Ok(AstExpr::Array(elems, loc))
    }
    fn looks_like_dict(&self) -> bool {
        let mut idx = self.pos + 1;
        while let Some(tok) = self.tokens.get(idx) {
            if matches!(tok.token_type, TokenType::Eol) {
                idx += 1;
            } else {
                break;
            }
        }
        let Some(first) = self.tokens.get(idx) else {
            return false;
        };
        if matches!(first.token_type, TokenType::Symbol(MySymbol::RBrace)) {
            return true;
        }
        let is_ident = matches!(first.token_type, TokenType::Identifier(_));
        let valid_key = matches!(
            first.token_type,
            TokenType::Identifier(_)
                | TokenType::Int(_)
                | TokenType::String(_, _)
                | TokenType::Keyword(MyKeyword::Nil | MyKeyword::True | MyKeyword::False)
        );
        if !valid_key {
            return false;
        }
        idx += 1;
        while let Some(tok) = self.tokens.get(idx) {
            if matches!(tok.token_type, TokenType::Eol) {
                idx += 1;
            } else {
                break;
            }
        }
        // matches!(
        //     self.tokens.get(idx).map(|t| &t.token_type),
        //     Some(TokenType::Symbol(MySymbol::Colon))
        // )
        match self.tokens.get(idx).map(|t| &t.token_type) {
            Some(TokenType::Symbol(MySymbol::Colon)) => true,
            Some(TokenType::Symbol(MySymbol::Comma | MySymbol::RBrace)) if is_ident => true,
            _ => false,
        }

    }
    fn parse_dict(&mut self) -> PResult<'p, 't, AstExpr<'a>> {
        let loc = self.expect_symbol(MySymbol::LBrace, "{")?;
        let mut entries = Vec::new();
        if !self.check_symbol(MySymbol::RBrace) {
            loop {
                let key_tok = self.peek().ok_or_else(|| self.expected("key"))?;
                let key_loc = key_tok.start_loc;
                // let key = match &key_tok.token_type {
                //     &TokenType::Identifier(name) => AstExpr::String(name, key_loc),
                //     &TokenType::Int(v) => AstExpr::Int(v.into(), key_loc),
                //     TokenType::String(s, _) => AstExpr::String(s.as_str(), key_loc),
                //     TokenType::Keyword(MyKeyword::True) => AstExpr::Bool(true, key_loc),
                //     TokenType::Keyword(MyKeyword::False) => AstExpr::Bool(false, key_loc),
                //     TokenType::Keyword(MyKeyword::Nil) => AstExpr::Nil(key_loc),
                //     _ => return Err(self.expected("key")),
                // };
                // self.advance();
                // self.expect_symbol(MySymbol::Colon, "colon")?;
                // let val = self.parse_expr()?;

                let (key, val) = match &key_tok.token_type {
                    &TokenType::Identifier(name) => {
                        self.advance();
                        let val = if self.eat_symbol(MySymbol::Colon).is_some() {
                            self.parse_expr()?
                        } else {
                            AstExpr::Var(name, key_loc)
                        };
                        (AstExpr::String(name, key_loc), val)
                    }
                    _ => {
                        let key = match &key_tok.token_type {
                            &TokenType::Int(v) => AstExpr::Int(v.into(), key_loc),
                            TokenType::String(s, _) => AstExpr::String(s.as_str(), key_loc),
                            TokenType::Keyword(MyKeyword::True) => AstExpr::Bool(true, key_loc),
                            TokenType::Keyword(MyKeyword::False) => AstExpr::Bool(false, key_loc),
                            TokenType::Keyword(MyKeyword::Nil) => AstExpr::Nil(key_loc),
                            _ => return Err(self.expected("key")),
                        };
                        self.advance();
                        self.expect_symbol(MySymbol::Colon, "colon")?;
                        let val = self.parse_expr()?;
                        (key, val)
                    }
                };

                entries.push((key, val));
                if self.eat_symbol(MySymbol::Comma).is_none() {
                    break;
                }
                if self.check_symbol(MySymbol::RBrace) {
                    break;
                }
            }
        }
        self.expect_symbol(MySymbol::RBrace, "closing brace")?;
        Ok(AstExpr::Dict(entries, loc))
    }

    #[inline]
    fn has_leading_eol(&self) -> bool {
        self.ate_eol || matches!(self.peek_raw().map(|t| &t.token_type), Some(TokenType::Eol))
    }

}
