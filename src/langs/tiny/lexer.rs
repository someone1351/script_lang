use std::path::Path;

use crate::{langs::tiny::CompileError, Loc};


pub struct Lexer<'p, 't> {
    pub src: &'t str,
    pub path: Option<&'p Path>,
    pub byte_pos: usize,
    pub pos: usize,
    pub row: usize,
    pub col: usize,
}

impl<'p, 't> Lexer<'p, 't> {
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
}
