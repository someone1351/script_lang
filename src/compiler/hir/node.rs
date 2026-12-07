use crate::{FloatVal, IntVal, Loc};



#[derive(Debug, Clone)]
pub enum FormatFieldType<'t> {
    Index(i64),
    Name(&'t str),
}


#[derive(Debug, Clone)]
pub enum FormatAccess<'t> {
    Field(FormatFieldType<'t>, Loc),
    Index(i64, Loc),
}

#[derive(Debug, Clone)]
pub enum FormatPlaceholder<'t> {
    Positional(Loc),
    Var {
        name: &'t str,
        loc: Loc,
        chain: Vec<FormatAccess<'t>>,
    },
}

#[derive(Debug, Clone)]
pub enum FormatItem<'t> {
    Text(&'t str),
    Placeholder(FormatPlaceholder<'t>),
}



//
#[derive(Debug, Clone)]
pub enum AccessStep<'a> {
    FieldName(&'a str, Loc),
    FieldIndex(IntVal, Loc),
    Index(HirExpr<'a>, Loc),
    Call(Vec<HirExpr<'a>>, Loc),
    CallField(&'a str, Vec<HirExpr<'a>>, Loc),
}

#[derive(Debug, Clone)]
pub enum FormatArg<'a> {
    Text(&'a str),
    Positional {
        expr: HirExpr<'a>,
        loc: Loc,
    },
    Var {
        name: &'a str,
        loc: Loc,
        chain: Vec<FormatAccess<'a>>,
    },
}

#[derive(Debug, Clone)]
pub enum HirExpr<'a> {
    Nil(Loc),
    Void(Loc),
    Bool(bool, Loc),
    Int(IntVal, Loc),
    Float(FloatVal, Loc),
    String(&'a str, Loc),
    Var(&'a str, Loc),
    Include(&'a str, Loc),

    Unary {
        op: &'static str,
        expr: Box<HirExpr<'a>>,
        loc: Loc,
    },
    Binary {
        op: &'static str,
        lhs: Box<HirExpr<'a>>,
        rhs: Box<HirExpr<'a>>,
        loc: Loc,
    },
    ShortCircuit {
        is_or: bool,
        terms: Vec<HirExpr<'a>>,
        loc: Loc,
    },

    GetChain {
        base: Box<HirExpr<'a>>,
        chain: Vec<AccessStep<'a>>,
    },
    SetChain {
        base: Box<HirExpr<'a>>,
        chain: Vec<AccessStep<'a>>,
        compound_op: Option<&'static str>,
        rhs: Box<HirExpr<'a>>,
        op_loc: Loc,
    },

    VarDecl {
        name: &'a str,
        init: Option<Box<HirExpr<'a>>>,
        loc: Loc,
    },
    SetVar {
        name: &'a str,
        compound_op: Option<&'static str>,
        rhs: Box<HirExpr<'a>>,
        loc: Loc,
    },

    Block(Vec<HirExpr<'a>>, Loc),
    IfChain {
        branches: Vec<(HirExpr<'a>, Vec<HirExpr<'a>>)>,
        else_body: Option<Vec<HirExpr<'a>>>,
        loc: Loc,
    },
    While {
        cond: Box<HirExpr<'a>>,
        body: Vec<HirExpr<'a>>,
        loc: Loc,
    },
    Loop {
        body: Vec<HirExpr<'a>>,
        loc: Loc,
    },
    ForRange {
        var: &'a str,
        from: Box<HirExpr<'a>>,
        to: Box<HirExpr<'a>>,
        inclusive: bool,
        body: Vec<HirExpr<'a>>,
        loc: Loc,
    },

    Break(Loc),
    Continue(Loc),
    Return(Option<Box<HirExpr<'a>>>, Loc),
    Label(&'a str, Loc),
    Goto(&'a str, Loc),

    Func {
        name: Option<&'a str>,
        params: Vec<&'a str>,
        variadic: bool,
        body: Vec<HirExpr<'a>>,
        loc: Loc,
    },
    CallFunc {
        name: &'a str,
        args: Vec<HirExpr<'a>>,
        loc: Loc,
    },
    CallVal {
        callee: Box<HirExpr<'a>>,
        args: Vec<HirExpr<'a>>,
        loc: Loc,
    },

    Array(Vec<HirExpr<'a>>, Loc),
    Dict(Vec<(HirExpr<'a>, HirExpr<'a>)>, Loc),

    Format {
        has_prefix: bool,
        items: Vec<FormatArg<'a>>,
        extra_args: Vec<HirExpr<'a>>,
        loc: Loc,
    },
    Print {
        expr: Box<HirExpr<'a>>,
        newline: bool,
        loc: Loc,
    },
}
