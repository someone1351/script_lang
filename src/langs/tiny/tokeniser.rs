use std::path::Path;
use crate::build::Loc;
use super::error::CompileError;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum TokenType<'t> {
    Ident(&'t str),
    Int(i64),
    Float(f64),
    String(String),
    LParen,
    RParen,
    LBrace,
    RBrace,
    Comma,
    Eq,
    Variadic,
    Sep,
}

#[derive(Debug, Clone)]
pub(super) struct Token<'t> {
    pub kind: TokenType<'t>,
    pub loc: Loc,
}

struct Lexer<'p, 't> {
    src: &'t str,
    path: Option<&'p Path>,
    byte_pos: usize,
    pos: usize,
    row: usize,
    col: usize,
}

impl<'p, 't> Lexer<'p, 't> {
    fn new(src: &'t str, path: Option<&'p Path>) -> Self {
        Self {
            src,
            path,
            byte_pos: 0,
            pos: 0,
            row: 1,
            col: 1,
        }
    }

    fn loc(&self) -> Loc {
        Loc {
            pos: self.pos,
            row: self.row,
            col: self.col,
            byte_pos: self.byte_pos,
        }
    }

    fn err<T>(&self, loc: Loc, msg: impl Into<String>) -> Result<T, CompileError<'p, 't>> {
        Err(CompileError::syntax(self.src, self.path, loc, msg))
    }

    fn peek(&self) -> Option<char> {
        self.src[self.byte_pos..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.byte_pos += c.len_utf8();
        self.pos += 1;
        if c == '\n' {
            self.row += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }
}

pub(super) fn tokenise<'p, 't>(
    src: &'t str,
    path: Option<&'p Path>,
) -> Result<Vec<Token<'t>>, CompileError<'p, 't>> {
    let mut lx = Lexer::new(src, path);
    let mut tokens: Vec<Token<'t>> = Vec::new();

    while let Some(c) = lx.peek() {
        let loc = lx.loc();
        match c {
            ' ' | '\t' | '\r' => {
                lx.bump();
            }
            '\n' | ';' => {
                lx.bump();
                if !matches!(tokens.last().map(|t| &t.kind), Some(TokenType::Sep)) {
                    tokens.push(Token {
                        kind: TokenType::Sep,
                        loc,
                    });
                }
            }
            '/' if lx.src[lx.byte_pos..].starts_with("//") => {
                while let Some(ch) = lx.peek() {
                    if ch == '\n' {
                        break;
                    }
                    lx.bump();
                }
            }
            '.' if lx.src[lx.byte_pos..].starts_with("...") => {
                lx.bump();
                lx.bump();
                lx.bump();
                tokens.push(Token { kind: TokenType::Variadic, loc });
            }
            '(' => {
                lx.bump();
                tokens.push(Token { kind: TokenType::LParen, loc });
            }
            ')' => {
                lx.bump();
                tokens.push(Token { kind: TokenType::RParen, loc });
            }
            '{' => {
                lx.bump();
                tokens.push(Token { kind: TokenType::LBrace, loc });
            }
            '}' => {
                lx.bump();
                tokens.push(Token { kind: TokenType::RBrace, loc });
            }
            ',' => {
                lx.bump();
                tokens.push(Token { kind: TokenType::Comma, loc });
            }
            '=' => {
                lx.bump();
                tokens.push(Token { kind: TokenType::Eq, loc });
            }
            '"' => {
                lx.bump();
                let mut out = String::new();
                let mut closed = false;
                while let Some(ch) = lx.bump() {
                    if ch == '"' {
                        closed = true;
                        break;
                    }
                    if ch == '\\' {
                        match lx.bump() {
                            Some('n') => out.push('\n'),
                            Some('r') => out.push('\r'),
                            Some('t') => out.push('\t'),
                            Some('\\') => out.push('\\'),
                            Some('"') => out.push('"'),
                            Some(other) => return lx.err(loc, format!("invalid escape '\\{other}'")),
                            None => break,
                        }
                    } else {
                        out.push(ch);
                    }
                }
                if !closed {
                    return lx.err(loc, "unterminated string");
                }
                tokens.push(Token {
                    kind: TokenType::String(out),
                    loc,
                });
            }
            _ if c.is_ascii_digit()
                || (c == '-' && lx.src[lx.byte_pos + 1..].starts_with(|n: char| n.is_ascii_digit())) =>
            {
                let start = lx.byte_pos;
                let mut is_float = false;
                lx.bump();
                while let Some(ch) = lx.peek() {
                    if ch.is_ascii_digit() {
                        lx.bump();
                    } else if ch == '.'
                        && !is_float
                        && lx.src[lx.byte_pos + 1..].starts_with(|n: char| n.is_ascii_digit())
                    {
                        is_float = true;
                        lx.bump();
                    } else {
                        break;
                    }
                }
                if lx.peek() == Some('.') && !lx.src[lx.byte_pos..].starts_with("...") {
                    return lx.err(loc, "invalid number literal");
                }
                let slice = &lx.src[start..lx.byte_pos];
                let kind = if is_float {
                    let v = slice
                        .parse::<f64>()
                        .map_err(|_| CompileError::syntax(src, path, loc, "invalid float"))?;
                    TokenType::Float(v)
                } else {
                    let v = slice
                        .parse::<i64>()
                        .map_err(|_| CompileError::syntax(src, path, loc, "invalid int"))?;
                    TokenType::Int(v)
                };
                tokens.push(Token { kind, loc });
            }
            _ if c.is_ascii_alphabetic() || c == '_' => {
                let start = lx.byte_pos;
                lx.bump();
                while let Some(ch) = lx.peek() {
                    if ch.is_ascii_alphanumeric() || ch == '_' {
                        lx.bump();
                    } else {
                        break;
                    }
                }
                tokens.push(Token {
                    kind: TokenType::Ident(&lx.src[start..lx.byte_pos]),
                    loc,
                });
            }
            _ => return lx.err(loc, format!("unexpected character '{c}'")),
        }
    }

    Ok(tokens)
}
