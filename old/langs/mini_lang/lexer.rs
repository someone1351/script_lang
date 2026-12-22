use std::path::Path;
use crate::build::Loc;
use crate::primitive_types::{FloatVal, IntVal};
use super::error::{CompileError, MiniErrorType};

#[derive(Debug, Clone)]
pub(super) enum TokKind<'t> {
    Int(IntVal),
    Float(FloatVal),
    Str(String),
    Sym(&'t str),
    LBrace,
    RBrace,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Sep,
}

#[derive(Debug, Clone)]
pub(super) struct Tok<'t> {
    pub kind: TokKind<'t>,
    pub loc: Loc,
}

pub(super) fn lex<'p, 't>(
    src: &'t str,
    path: Option<&'p Path>,
) -> Result<Vec<Tok<'t>>, CompileError<'p, 't>> {
    let mut toks = Vec::new();
    let mut loc = Loc::one();
    let mut idx = 0;

    let advance = |idx: &mut usize, loc: &mut Loc, bytes: usize| {
        let slice = &src[*idx..*idx + bytes];
        loc.calc(slice);
        *idx += bytes;
    };

    while idx < src.len() {
        let rest = &src[idx..];
        let c = rest.chars().next().unwrap();

        if c == ' ' || c == '\t' || c == '\r' {
            advance(&mut idx, &mut loc, c.len_utf8());
            continue;
        }

        if c == '#' && !rest.starts_with("#[") {
            let end = rest.find('\n').unwrap_or(rest.len());
            advance(&mut idx, &mut loc, end);
            continue;
        }

        if c == '\n' || c == ';' {
            let tok_loc = loc;
            advance(&mut idx, &mut loc, 1);
            if !matches!(toks.last(), Some(Tok { kind: TokKind::Sep, .. })) {
                toks.push(Tok { kind: TokKind::Sep, loc: tok_loc });
            }
            continue;
        }

        if matches!(c, '{' | '}' | '(' | ')' | '[' | ']' | ',' | ':') {
            let tok_loc = loc;
            advance(&mut idx, &mut loc, 1);
            let kind = match c {
                '{' => TokKind::LBrace,
                '}' => TokKind::RBrace,
                '(' => TokKind::LParen,
                ')' => TokKind::RParen,
                '[' => TokKind::LBracket,
                ']' => TokKind::RBracket,
                ',' => TokKind::Comma,
                ':' => TokKind::Colon,
                _ => unreachable!(),
            };
            toks.push(Tok { kind, loc: tok_loc });
            continue;
        }

        if c == '"' {
            let start_loc = loc;
            advance(&mut idx, &mut loc, 1);
            let mut out = String::new();
            let mut closed = false;

            while idx < src.len() {
                let ch = src[idx..].chars().next().unwrap();
                if ch == '"' {
                    advance(&mut idx, &mut loc, 1);
                    closed = true;
                    break;
                } else if ch == '\\' {
                    let esc_loc = loc;
                    advance(&mut idx, &mut loc, 1);
                    let Some(esc) = src[idx..].chars().next() else {
                        return Err(CompileError::syntax(src, path, start_loc, MiniErrorType::UnterminatedString));
                    };
                    advance(&mut idx, &mut loc, esc.len_utf8());
                    match esc {
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        '\\' => out.push('\\'),
                        '"' => out.push('"'),
                        other => {
                            return Err(CompileError::syntax(src, path, esc_loc, MiniErrorType::InvalidEscape(other)));
                        }
                    }
                } else {
                    out.push(ch);
                    advance(&mut idx, &mut loc, ch.len_utf8());
                }
            }

            if !closed {
                return Err(CompileError::syntax(src, path, start_loc, MiniErrorType::UnterminatedString));
            }
            toks.push(Tok { kind: TokKind::Str(out), loc: start_loc });
            continue;
        }

        let start_loc = loc;
        let end = rest
            .find(|ch: char| ch.is_whitespace() || matches!(ch, '{' | '}' | '(' | ')' | '[' | ']' | ',' | ':' | ';' | '#' | '"'))
            .unwrap_or(rest.len());
        let word = if end == 0 && rest.starts_with("#[") {
            "#"
        } else {
            &rest[..end]
        };
        advance(&mut idx, &mut loc, word.len());

        let first = word.chars().next().unwrap();
        let is_num = first.is_ascii_digit()
            || ((first == '-' || first == '+') && word.len() > 1 && word.as_bytes()[1].is_ascii_digit());

        if is_num {
            if word.contains('.') {
                let v = word.parse::<FloatVal>().map_err(|_| {
                    CompileError::syntax(src, path, start_loc, MiniErrorType::InvalidNumber)
                })?;
                toks.push(Tok { kind: TokKind::Float(v), loc: start_loc });
            } else {
                let v = word.parse::<IntVal>().map_err(|_| {
                    CompileError::syntax(src, path, start_loc, MiniErrorType::InvalidNumber)
                })?;
                toks.push(Tok { kind: TokKind::Int(v), loc: start_loc });
            }
        } else {
            toks.push(Tok { kind: TokKind::Sym(word), loc: start_loc });
        }
    }

    Ok(toks)
}
