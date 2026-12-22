use std::path::Path;
use crate::build::Loc;
use crate::primitive_types::{FloatVal, IntVal};
use super::error::{CompileError, MiniErrorType};
use super::lexer::{Tok, TokKind};

#[derive(Debug, Clone)]
pub(super) enum FmtPart {
    Lit(String),
    Positional,
    Var(String),
}

#[derive(Debug, Clone)]
pub(super) enum Atom<'t> {
    Int(IntVal, Loc),
    Float(FloatVal, Loc),
    Str(String, Loc),
    Sym(&'t str, Loc),
    Block(Vec<Stmt<'t>>, Loc),
    Array(Vec<Atom<'t>>, Loc),
    Dict(Vec<(Atom<'t>, Atom<'t>)>, Loc),
    Format {
        parts: Option<Vec<FmtPart>>,
        args: Vec<Atom<'t>>,
        loc: Loc,
    },
    Call {
        name: &'t str,
        args: Vec<Atom<'t>>,
        loc: Loc,
    },
    Prefix {
        op: &'t str,
        args: Vec<Atom<'t>>,
        loc: Loc,
    },
}

impl<'t> Atom<'t> {
    pub fn loc(&self) -> Loc {
        match self {
            Atom::Int(_, l)
            | Atom::Float(_, l)
            | Atom::Str(_, l)
            | Atom::Sym(_, l)
            | Atom::Block(_, l)
            | Atom::Array(_, l)
            | Atom::Dict(_, l)
            | Atom::Format { loc: l, .. }
            | Atom::Call { loc: l, .. }
            | Atom::Prefix { loc: l, .. } => *l,
        }
    }

    pub fn as_sym(&self) -> Option<(&'t str, Loc)> {
        if let Atom::Sym(s, l) = self { Some((*s, *l)) } else { None }
    }

    pub fn as_str(&self) -> Option<(&str, Loc)> {
        if let Atom::Str(s, l) = self { Some((s.as_str(), *l)) } else { None }
    }

    pub fn as_block(&self) -> Option<(&[Stmt<'t>], Loc)> {
        if let Atom::Block(b, l) = self { Some((b.as_slice(), *l)) } else { None }
    }
}

#[derive(Debug, Clone)]
pub(super) struct Stmt<'t> {
    pub atoms: Vec<Atom<'t>>,
    pub loc: Loc,
}

fn skip_seps(toks: &[Tok<'_>], pos: &mut usize) {
    while matches!(toks.get(*pos), Some(Tok { kind: TokKind::Sep, .. })) {
        *pos += 1;
    }
}
pub(super) fn parse_fmt_parts<'p, 't>(
    fmt: &str,
    loc: Loc,
    src: &'t str,
    path: Option<&'p Path>,
) -> Result<Vec<FmtPart>, CompileError<'p, 't>> {
    let mut parts = Vec::new();
    let mut lit = String::new();
    let mut chars = fmt.char_indices().peekable();

    while let Some((i, c)) = chars.next() {
        if c == '{' {
            if let Some(&(_, '{')) = chars.peek() {
                chars.next();
                lit.push('{');
                continue;
            }
            if !lit.is_empty() {
                parts.push(FmtPart::Lit(std::mem::take(&mut lit)));
            }
            let start = i + 1;
            let mut end = None;
            while let Some((j, ch)) = chars.next() {
                if ch == '}' {
                    end = Some(j);
                    break;
                }
            }
            let Some(end) = end else {
                return Err(CompileError::syntax(
                    src,
                    path,
                    loc,
                    MiniErrorType::InvalidSyntax("unclosed '{' in format string"),
                ));
            };
            let inner = fmt[start..end].trim();
            if inner.is_empty() {
                parts.push(FmtPart::Positional);
            } else {
                parts.push(FmtPart::Var(inner.to_string()));
            }
        } else if c == '}' {
            if let Some(&(_, '}')) = chars.peek() {
                chars.next();
                lit.push('}');
            } else {
                return Err(CompileError::syntax(
                    src,
                    path,
                    loc,
                    MiniErrorType::InvalidSyntax("unmatched '}' in format string"),
                ));
            }
        } else {
            lit.push(c);
        }
    }
    if !lit.is_empty() {
        parts.push(FmtPart::Lit(lit));
    }
    Ok(parts)
}
pub(super) fn parse_atom<'p, 't>(
    toks: &[Tok<'t>],
    pos: &mut usize,
    allow_space_call: bool,
    src: &'t str,
    path: Option<&'p Path>,
) -> Result<Atom<'t>, CompileError<'p, 't>> {
    let tok = &toks[*pos];
    match &tok.kind {
        TokKind::Int(v) => { *pos += 1; Ok(Atom::Int(*v, tok.loc)) }
        TokKind::Float(v) => { *pos += 1; Ok(Atom::Float(*v, tok.loc)) }
        TokKind::Str(s) => { *pos += 1; Ok(Atom::Str(s.clone(), tok.loc)) }
        TokKind::LBrace => {
            let lbrace_loc = tok.loc;
            *pos += 1;
            let inner = parse_block(toks, pos, true, src, path)?;
            Ok(Atom::Block(inner, lbrace_loc))
        }
        TokKind::Sym("#") if matches!(toks.get(*pos + 1), Some(Tok { kind: TokKind::LBracket, .. })) => {
            let dict_loc = tok.loc;
            *pos += 2;
            let entries = parse_dict_entries(toks, pos, dict_loc, src, path)?;
            Ok(Atom::Dict(entries, dict_loc))
        }
        TokKind::LBracket => {
            let lbrack_loc = tok.loc;
            *pos += 1;
            let items = parse_delimited_atoms(toks, pos, lbrack_loc, TokKind::RBracket, MiniErrorType::UnclosedBracket, src, path)?;
            Ok(Atom::Array(items, lbrack_loc))
        }
        TokKind::Sym(sym) => {
            let sym_loc = tok.loc;
            *pos += 1;
            let next_is_lparen = matches!(toks.get(*pos), Some(Tok { kind: TokKind::LParen, .. }));
            let is_adjacent = matches!(
                toks.get(*pos),
                Some(Tok { kind: TokKind::LParen, loc }) if loc.pos == sym_loc.pos + sym.len()
            );
            let is_kw = matches!(*sym, "if" | "elif" | "while" | "return");
            let is_call = next_is_lparen && (is_adjacent || (allow_space_call && !is_kw));

            if is_call {
                *pos += 1;
                let mut args = parse_call_args(toks, pos, sym_loc, src, path)?;
                if matches!(*sym, "format" | "print" | "println") {
                    let parts = match args.first() {
                        Some(Atom::Str(fmt_str, fmt_loc)) => {
                            let p = parse_fmt_parts(fmt_str, *fmt_loc, src, path)?;
                            args.remove(0);
                            Some(p)
                        }
                        _ => None,
                    };
                    if *sym == "format" {
                        return Ok(Atom::Format { parts, args, loc: sym_loc });
                    }
                    let fmt_atom = Atom::Format { parts, args, loc: sym_loc };
                    return Ok(Atom::Call { name: sym, args: vec![fmt_atom], loc: sym_loc });
                }
                Ok(Atom::Call { name: sym, args, loc: sym_loc })
            } else {
                Ok(Atom::Sym(sym, sym_loc))
            }
        }
        TokKind::LParen => {
            let lparen_loc = tok.loc;
            *pos += 1;
            skip_seps(toks, pos);

            let Some(Tok { kind: TokKind::Sym(op), .. }) = toks.get(*pos) else {
                let err_loc = toks.get(*pos).map(|t| t.loc).unwrap_or(lparen_loc);
                return Err(CompileError::syntax(src, path, err_loc, MiniErrorType::ExpectedSymbol));
            };
            let op = *op;
            *pos += 1;

            let mut args = Vec::new();
            loop {
                skip_seps(toks, pos);
                let Some(next) = toks.get(*pos) else {
                    return Err(CompileError::syntax(src, path, lparen_loc, MiniErrorType::UnclosedParen));
                };
                match next.kind {
                    TokKind::RParen => { *pos += 1; break; }
                    TokKind::Comma => {
                        return Err(CompileError::syntax(src, path, next.loc, MiniErrorType::InvalidSyntax("prefix expressions use spaces, not commas")));
                    }
                    TokKind::RBrace => {
                        return Err(CompileError::syntax(src, path, next.loc, MiniErrorType::UnexpectedClosingBrace));
                    }
                    _ => args.push(parse_atom(toks, pos, false, src, path)?),
                }
            }

            if args.is_empty() {
                return Err(CompileError::syntax(src, path, lparen_loc, MiniErrorType::InvalidSyntax("prefix expression requires at least one argument")));
            }
            Ok(Atom::Prefix { op, args, loc: lparen_loc })
        }
        TokKind::RBrace => Err(CompileError::syntax(src, path, tok.loc, MiniErrorType::UnexpectedClosingBrace)),
        TokKind::RParen => Err(CompileError::syntax(src, path, tok.loc, MiniErrorType::UnexpectedClosingParen)),
        TokKind::RBracket => Err(CompileError::syntax(src, path, tok.loc, MiniErrorType::UnexpectedClosingBracket)),
        TokKind::Comma => Err(CompileError::syntax(src, path, tok.loc, MiniErrorType::UnexpectedComma)),
        TokKind::Colon => Err(CompileError::syntax(src, path, tok.loc, MiniErrorType::UnexpectedColon)),
        TokKind::Sep => unreachable!(),
    }
}
fn parse_delimited_atoms<'p, 't>(
    toks: &[Tok<'t>],
    pos: &mut usize,
    open_loc: Loc,
    close_kind: TokKind<'static>,
    unclosed_err: MiniErrorType,
    src: &'t str,
    path: Option<&'p Path>,
) -> Result<Vec<Atom<'t>>, CompileError<'p, 't>> {
    let mut items = Vec::new();
    let is_close = |k: &TokKind<'_>| std::mem::discriminant(k) == std::mem::discriminant(&close_kind);

    loop {
        skip_seps(toks, pos);
        let Some(tok) = toks.get(*pos) else {
            return Err(CompileError::syntax(src, path, open_loc, unclosed_err));
        };
        if is_close(&tok.kind) { *pos += 1; break; }

        let mut elem_atoms = Vec::new();
        loop {
            skip_seps(toks, pos);
            let Some(next) = toks.get(*pos) else {
                return Err(CompileError::syntax(src, path, open_loc, unclosed_err));
            };
            if matches!(next.kind, TokKind::Comma) || is_close(&next.kind) { break; }
            elem_atoms.push(parse_atom(toks, pos, true, src, path)?);
        }

        let elem = if elem_atoms.len() == 1 {
            elem_atoms.pop().unwrap()
        } else {
            let first_loc = elem_atoms[0].loc();
            let Some((op, _)) = elem_atoms[0].as_sym() else {
                return Err(CompileError::syntax(src, path, first_loc, MiniErrorType::InvalidSyntax("expected ',' or closing delimiter")));
            };
            Atom::Prefix { op, args: elem_atoms.into_iter().skip(1).collect(), loc: first_loc }
        };
        items.push(elem);

        let Some(sep_tok) = toks.get(*pos) else {
            return Err(CompileError::syntax(src, path, open_loc, unclosed_err));
        };
        if matches!(sep_tok.kind, TokKind::Comma) {
            *pos += 1;
        } else if is_close(&sep_tok.kind) {
            *pos += 1;
            break;
        }
    }
    Ok(items)
}

fn parse_call_args<'p, 't>(
    toks: &[Tok<'t>],
    pos: &mut usize,
    call_loc: Loc,
    src: &'t str,
    path: Option<&'p Path>,
) -> Result<Vec<Atom<'t>>, CompileError<'p, 't>> {
    parse_delimited_atoms(toks, pos, call_loc, TokKind::RParen, MiniErrorType::UnclosedParen, src, path)
}

fn parse_dict_entries<'p, 't>(
    toks: &[Tok<'t>],
    pos: &mut usize,
    open_loc: Loc,
    src: &'t str,
    path: Option<&'p Path>,
) -> Result<Vec<(Atom<'t>, Atom<'t>)>, CompileError<'p, 't>> {
    let mut entries = Vec::new();
    loop {
        skip_seps(toks, pos);
        let Some(tok) = toks.get(*pos) else {
            return Err(CompileError::syntax(src, path, open_loc, MiniErrorType::UnclosedBracket));
        };
        if matches!(tok.kind, TokKind::RBracket) { *pos += 1; break; }

        let key = match &tok.kind {
            TokKind::Sym(s) => { *pos += 1; Atom::Str((*s).to_string(), tok.loc) }
            _ => parse_atom(toks, pos, true, src, path)?,
        };

        skip_seps(toks, pos);
        let Some(colon) = toks.get(*pos) else {
            return Err(CompileError::syntax(src, path, open_loc, MiniErrorType::UnclosedBracket));
        };
        if !matches!(colon.kind, TokKind::Colon) {
            return Err(CompileError::syntax(src, path, colon.loc, MiniErrorType::InvalidSyntax("expected ':' after dict key")));
        }
        *pos += 1;

        skip_seps(toks, pos);
        let val = parse_atom(toks, pos, true, src, path)?;
        entries.push((key, val));

        skip_seps(toks, pos);
        match toks.get(*pos) {
            Some(Tok { kind: TokKind::Comma, .. }) => *pos += 1,
            Some(Tok { kind: TokKind::RBracket, .. }) => { *pos += 1; break; }
            Some(other) => {
                return Err(CompileError::syntax(src, path, other.loc, MiniErrorType::InvalidSyntax("expected ',' or ']' in dict literal")));
            }
            None => return Err(CompileError::syntax(src, path, open_loc, MiniErrorType::UnclosedBracket)),
        }
    }
    Ok(entries)
}

pub(super) fn parse_block<'p, 't>(
    toks: &[Tok<'t>],
    pos: &mut usize,
    in_braces: bool,
    src: &'t str,
    path: Option<&'p Path>,
) -> Result<Vec<Stmt<'t>>, CompileError<'p, 't>> {
    let mut stmts = Vec::new();
    let mut cur_atoms: Vec<Atom<'t>> = Vec::new();

    while *pos < toks.len() {
        let tok = &toks[*pos];
        match &tok.kind {
            TokKind::Sep => {
                *pos += 1;
                if !cur_atoms.is_empty() {
                    let loc = cur_atoms[0].loc();
                    stmts.push(Stmt { atoms: std::mem::take(&mut cur_atoms), loc });
                }
            }
            TokKind::RBrace => {
                if !in_braces {
                    return Err(CompileError::syntax(src, path, tok.loc, MiniErrorType::UnexpectedClosingBrace));
                }
                *pos += 1;
                if !cur_atoms.is_empty() {
                    let loc = cur_atoms[0].loc();
                    stmts.push(Stmt { atoms: cur_atoms, loc });
                }
                return Ok(stmts);
            }
            _ => {
                let is_var_name = cur_atoms.len() == 1
                    && matches!(cur_atoms[0].as_sym(), Some(("var" | "set", _)));
                cur_atoms.push(parse_atom(toks, pos, !is_var_name, src, path)?);
            }
        }
    }

    if in_braces {
        let eof_loc = toks.last().map(|t| t.loc).unwrap_or_else(Loc::one);
        return Err(CompileError::syntax(src, path, eof_loc, MiniErrorType::UnclosedBrace));
    }

    if !cur_atoms.is_empty() {
        let loc = cur_atoms[0].loc();
        stmts.push(Stmt { atoms: cur_atoms, loc });
    }
    Ok(stmts)
}
