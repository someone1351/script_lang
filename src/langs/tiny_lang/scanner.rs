use super::error::CompileError;
use crate::build::Loc;
use std::path::Path;

#[derive(Clone, Copy)]
pub struct Scanner<'p, 't> {
    pub src: &'t str,
    pub path: Option<&'p Path>,
    pub byte_pos: usize,
    pos: usize,
    row: usize,
    col: usize,
}

impl<'p, 't> Scanner<'p, 't> {
    pub fn new(src: &'t str, path: Option<&'p Path>) -> Self {
        Self {
            src,
            path,
            byte_pos: 0,
            pos: 0,
            row: 1,
            col: 1,
        }
    }

    pub fn loc(&self) -> Loc {
        Loc {
            pos: self.pos,
            row: self.row,
            col: self.col,
            byte_pos: self.byte_pos,
        }
    }

    pub fn err<T>(&self, loc: Loc, msg: impl Into<String>) -> Result<T, CompileError<'p, 't>> {
        Err(CompileError::syntax(self.src, self.path, loc, msg))
    }

    pub fn peek(&self) -> Option<char> {
        self.src[self.byte_pos..].chars().next()
    }

    pub fn bump(&mut self) -> Option<char> {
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

    pub fn skip_ws(&mut self, skip_seps: bool) -> bool {
        let mut saw_sep = false;
        while let Some(c) = self.peek() {
            match c {
                ' ' | '\t' | '\r' => { self.bump(); }
                '\n' | ';' if skip_seps => { saw_sep = true; self.bump(); }
                '/' if self.src[self.byte_pos..].starts_with("//") => {
                    while let Some(ch) = self.peek() {
                        if ch == '\n' { break; }
                        self.bump();
                    }
                }
                _ => break,
            }
        }
        saw_sep
    }

    pub fn eat(&mut self, ch: char) -> bool {
        if self.peek() == Some(ch) {
            self.bump();
            true
        } else {
            false
        }
    }

    pub fn take_ident(&mut self) -> Option<(&'t str, Loc)> {
        let start = self.byte_pos;
        let loc = self.loc();
        let first = self.peek()?;
        if !(first.is_ascii_alphabetic() || first == '_') {
            return None;
        }
        self.bump();
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == '_' || c == '.' {
                self.bump();
            } else {
                break;
            }
        }
        Some((&self.src[start..self.byte_pos], loc))
    }
}
