use std::fmt;
use std::path::Path;
use crate::build::Loc;
// use crate::compiler::lir::LirCompileError;
use crate::compiler::lir::error::LirCompileError;
use crate::compiler::ast::AstError;
use crate::compiler::hir::HirErrorType;

#[derive(Debug, Clone)]
pub enum CompileErrorType {
    Syntax(String),
    Ast(AstError),
    Lir(LirCompileError),
    Hir(HirErrorType),
}

#[derive(Debug, Clone)]
pub struct CompileError<'p, 't> {
    pub src: Option<&'t str>,
    pub path: Option<&'p Path>,
    pub loc: Loc,
    pub error_type: CompileErrorType,
}

impl<'p, 't> CompileError<'p, 't> {
    pub fn syntax(src: &'t str, path: Option<&'p Path>, loc: Loc, msg: impl Into<String>) -> Self {
        Self { src: Some(src), path, loc, error_type: CompileErrorType::Syntax(msg.into()) }
    }
}
impl fmt::Display for CompileError<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(p) = self.path {
            writeln!(f, "In {:?}:", p)?;
        }
        writeln!(
            f,
            "Error {:?} at line {}, column {}",
            self.error_type, self.loc.row, self.loc.col
        )?;
        if let Some(src) = self.src {
            if let Some(line_str) = src.lines().nth(self.loc.row.saturating_sub(1)) {
                writeln!(f, "  {}", line_str)?;
                let pad = " ".repeat(self.loc.col.saturating_sub(1));
                writeln!(f, "  {}^", pad)?;
            }
        }
        Ok(())
    }
}
