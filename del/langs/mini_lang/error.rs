use std::path::Path;
use crate::build::{error_msg, Loc};
use crate::compiler::ast::error::AstCompileErrorType;
use crate::compiler::builder::BuilderErrorTypeWrapper;

#[derive(Debug, Clone)]
pub enum MiniErrorType {
    UnterminatedString,
    InvalidEscape(char),
    InvalidNumber,
    UnclosedBrace,
    UnexpectedClosingBrace,
    UnclosedParen,
    UnexpectedClosingParen,
    UnclosedBracket,
    UnexpectedClosingBracket,
    UnexpectedComma,
    UnexpectedColon,
    ExpectedSymbol,
    ExpectedString,
    ExpectedBlock,
    InvalidSyntax(&'static str),
    BreakNotInLoop,
    ContinueNotInLoop,
    ReturnNotInFunc,
    VariadicMustBeLast,
}

#[derive(Debug, Clone)]
pub enum CompileErrorType {
    Syntax(MiniErrorType),
    Builder(BuilderErrorTypeWrapper<MiniErrorType>),
    Ast(AstCompileErrorType),
}

#[derive(Debug, Clone)]
pub struct CompileError<'p, 't> {
    pub src: Option<&'t str>,
    pub path: Option<&'p Path>,
    pub loc: Loc,
    pub error_type: CompileErrorType,
}

impl<'p, 't> CompileError<'p, 't> {
    pub(super) fn syntax(src: &'t str, path: Option<&'p Path>, loc: Loc, err: MiniErrorType) -> Self {
        Self { src: Some(src), path, loc, error_type: CompileErrorType::Syntax(err) }
    }

    pub fn msg(&self) -> String {
        error_msg(&self.error_type, self.loc, self.src, self.path)
    }
}

impl<'p, 't> std::fmt::Display for CompileError<'p, 't> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", error_msg(&self.error_type, self.loc, self.src, self.path))
    }
}

impl<'p, 't> std::error::Error for CompileError<'p, 't> {
    fn description(&self) -> &str {
        "scriptlang compile error"
    }
}

impl std::fmt::Display for MiniErrorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnterminatedString => write!(f, "unterminated string literal"),
            Self::InvalidEscape(c) => write!(f, "invalid string escape '\\{c}'"),
            Self::InvalidNumber => write!(f, "invalid number literal"),
            Self::UnclosedBrace => write!(f, "unclosed '{{'"),
            Self::UnexpectedClosingBrace => write!(f, "unexpected '}}'"),
            Self::UnclosedParen => write!(f, "unclosed '('"),
            Self::UnexpectedClosingParen => write!(f, "unexpected ')'"),
            Self::UnclosedBracket => write!(f, "unclosed '['"),
            Self::UnexpectedClosingBracket => write!(f, "unexpected ']'"),
            Self::UnexpectedComma => write!(f, "unexpected ','"),
            Self::UnexpectedColon => write!(f, "unexpected ':'"),
            Self::ExpectedSymbol => write!(f, "expected a symbol"),
            Self::ExpectedString => write!(f, "expected a string literal"),
            Self::ExpectedBlock => write!(f, "expected a '{{ ... }}' block"),
            Self::InvalidSyntax(msg) => write!(f, "{msg}"),
            Self::BreakNotInLoop => write!(f, "'break' used outside of a loop"),
            Self::ContinueNotInLoop => write!(f, "'continue' used outside of a loop"),
            Self::ReturnNotInFunc => write!(f, "'return' used outside of a function"),
            Self::VariadicMustBeLast => write!(f, "'...' must be the last parameter"),
        }
    }
}

impl std::fmt::Display for CompileErrorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Syntax(e) => write!(f, "{e}"),
            Self::Builder(BuilderErrorTypeWrapper::Builder(e)) => write!(f, "{e}"),
            Self::Builder(BuilderErrorTypeWrapper::Ast(e)) => write!(f, "{e:?}"),
            Self::Ast(e) => write!(f, "{e:?}"),
        }
    }
}
