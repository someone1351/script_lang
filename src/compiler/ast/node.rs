use crate::Loc;


use super::format::*;

//
#[derive(Debug, Clone)]
pub enum AccessStep<'a> {
    FieldName(&'a str, Loc),
    FieldIndex(i64, Loc), //IntVal
    Index(AstExpr<'a>, Loc),
    Call(Vec<AstExpr<'a>>, Loc),
    CallField(&'a str, Vec<AstExpr<'a>>, Loc),
}

#[derive(Debug, Clone)]
pub enum FormatArg<'a> {
    Text(&'a str),
    Positional {
        expr: AstExpr<'a>,
        loc: Loc,
        spec: FormatSpec,
        star_prec: Option<Box<AstExpr<'a>>>,
    },
    Var {
        name: &'a str,
        loc: Loc,
        chain: Vec<FormatAccess<'a>>,
        spec: FormatSpec,
        star_prec: Option<Box<AstExpr<'a>>>,
    },
}
// #[derive(Debug, Clone)]
// pub enum FormatArgPrecision<'a> {
//     Integer(usize),
//     Star(Box<AstExpr<'a>>),
// }

#[derive(Debug, Clone)]
pub enum AstExpr<'a> {
    Nil(Loc),
    Void(Loc),
    Bool(bool, Loc),
    Int(i64, Loc), //IntVal
    Float(f64, Loc), //FloatVal
    String(&'a str, Loc),
    Var(&'a str, Loc),
    Include(&'a str, Loc),

    Unary {
        op: &'static str,
        expr: Box<AstExpr<'a>>,
        loc: Loc,
    },
    Binary {
        op: &'static str,
        lhs: Box<AstExpr<'a>>,
        rhs: Box<AstExpr<'a>>,
        loc: Loc,
    },
    ShortCircuit {
        is_or: bool,
        terms: Vec<AstExpr<'a>>,
        loc: Loc,
    },

    GetChain {
        base: Box<AstExpr<'a>>,
        chain: Vec<AccessStep<'a>>,
    },
    SetChain {
        base: Box<AstExpr<'a>>,
        chain: Vec<AccessStep<'a>>,
        compound_op: Option<&'static str>,
        rhs: Box<AstExpr<'a>>,
        op_loc: Loc,
    },

    VarDecl {
        name: &'a str,
        init: Option<Box<AstExpr<'a>>>,
        loc: Loc,
    },
    SetVar {
        name: &'a str,
        compound_op: Option<&'static str>,
        rhs: Box<AstExpr<'a>>,
        name_loc: Loc,
        op_loc: Loc,
    },

    Block(Vec<AstExpr<'a>>, Loc),
    IfChain {
        branches: Vec<(AstExpr<'a>, Vec<AstExpr<'a>>)>,
        else_body: Option<Vec<AstExpr<'a>>>,
        loc: Loc,
    },
    While {
        cond: Box<AstExpr<'a>>,
        body: Vec<AstExpr<'a>>,
        loc: Loc,
    },
    Loop {
        body: Vec<AstExpr<'a>>,
        loc: Loc,
    },
    ForRange {
        var: &'a str,
        from: Box<AstExpr<'a>>,
        to: Box<AstExpr<'a>>,
        inclusive: bool,
        body: Vec<AstExpr<'a>>,
        loc: Loc,
    },

    Break(Loc),
    Continue(Loc),
    Return(Option<Box<AstExpr<'a>>>, Loc),
    Label(&'a str, Loc),
    Goto(&'a str, Loc),

    Func {
        name: Option<&'a str>,
        params: Vec<&'a str>,
        variadic: bool,
        body: Vec<AstExpr<'a>>,
        loc: Loc,
    },
    CallFunc {
        name: &'a str,
        args: Vec<AstExpr<'a>>,
        loc: Loc,
    },
    CallVal {
        callee: Box<AstExpr<'a>>,
        args: Vec<AstExpr<'a>>,
        loc: Loc,
    },

    Array(Vec<AstExpr<'a>>, Loc),
    Dict(Vec<(AstExpr<'a>, AstExpr<'a>)>, Loc),

    Format {
        has_prefix: bool,
        items: Vec<FormatArg<'a>>,
        extra_args: Vec<AstExpr<'a>>,
        loc: Loc,
    },
    Print {
        expr: Box<AstExpr<'a>>,
        newline: bool,
        loc: Loc,
    },
}
