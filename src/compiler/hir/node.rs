use std::borrow::Cow;

use crate::Loc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VarId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LabelId(pub usize);

#[derive(Debug, Clone)]
pub enum HirAccessStep<'a> {
    FieldName(&'a str, Loc),
    FieldIndex(i64, Loc),
    Index(HirExpr<'a>, Loc),
    Call(Vec<HirExpr<'a>>, Loc),
    CallField(&'a str, Vec<HirExpr<'a>>, Loc),
}

#[derive(Debug, Clone)]
pub enum HirExpr<'a> {
    // Literals
    Nil(Loc),
    Void(Loc),
    Bool(bool, Loc),
    Int(i64, Loc),
    Float(f64, Loc),
    String(Cow<'a, str>, Loc),
    Include(&'a str, Loc),

    // Resolved Variables (No shadowing, no string lookups)
    LocalVar{id:VarId,allow_undefined: bool,last_use: bool,loc:Loc,}, // (VarId, Loc),
    GlobalConst{name:&'a str, allow_undefined:bool, loc:Loc,}, //(&'a str, bool, Loc),
    VarDecl {
        id: VarId,
        name: &'a str,
        init: Option<Box<HirExpr<'a>>>,
        loc: Loc,
    },
    SetLocal {
        id: VarId,
        rhs: Box<HirExpr<'a>>,
        loc: Loc,
    },

    // Operations & Disambiguated Calls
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
    ToString(Box<HirExpr<'a>>, Loc),
    CallMethod {
        name: &'a str,
        args: Vec<HirExpr<'a>>,
        const_fallback: bool,
        loc: Loc,
    },
    CallVal {
        callee: Box<HirExpr<'a>>,
        call_name: Option<&'a str>,
        args: Vec<HirExpr<'a>>,
        loc: Loc,
    },

    // Containers & Chains
    Array(Vec<HirExpr<'a>>, Loc),
    Dict(Vec<(HirExpr<'a>, HirExpr<'a>)>, Loc),
    GetChain {
        base: Box<HirExpr<'a>>,
        chain: Vec<HirAccessStep<'a>>,
    },
    SetChain {
        base: Box<HirExpr<'a>>,
        chain: Vec<HirAccessStep<'a>>,
        compound_op: Option<&'static str>,
        rhs: Box<HirExpr<'a>>,
        op_loc: Loc,
    },

    // Canonical Control Flow (ForRange & While desugared into Loop + IfChain + Break)
    Block(Vec<HirExpr<'a>>, Loc),
    IfChain {
        branches: Vec<(HirExpr<'a>, Vec<HirExpr<'a>>)>,
        else_body: Option<Vec<HirExpr<'a>>>,
        loc: Loc,
    },
    Loop {
        body: Vec<HirExpr<'a>>,
        step: Option<Vec<HirExpr<'a>>>,
        loc: Loc,
    },
    Break(Loc),
    Continue(Loc),
    Return(Option<Box<HirExpr<'a>>>, Loc),

    // Resolved Labels & Gotos
    Label{label_id:LabelId, name:&'a str, loc:Loc},
    Goto{label_id:LabelId, loc:Loc},

    // Functions
    Func {
        var_id: Option<VarId>,
        name: Option<&'a str>,
        params: Vec<(VarId, &'a str)>,
        variadic: bool,
        body: Vec<HirExpr<'a>>,
        loc: Loc,
    },
}



impl<'a> HirExpr<'a> {
    pub fn is_owned_rvalue(&self) -> bool {
        match self {
            // Freshly allocated values, literals, and call results
            HirExpr::Nil(_)
            | HirExpr::Void(_)
            | HirExpr::Bool(..)
            | HirExpr::Int(..)
            | HirExpr::Float(..)
            | HirExpr::String(..)
            | HirExpr::Array(..)
            | HirExpr::Dict(..)
            | HirExpr::Func { .. }
            | HirExpr::CallMethod { .. }
            | HirExpr::CallVal { .. }
            | HirExpr::Unary { .. }
            | HirExpr::Binary { .. }
            | HirExpr::ToString(..) => true,

            // Compound control-flow expressions are owned only if every tail branch is owned
            HirExpr::Block(stmts, _) => stmts.last().is_some_and(|s| s.is_owned_rvalue()),
            HirExpr::ShortCircuit { terms, .. } => terms.iter().all(|t| t.is_owned_rvalue()),
            HirExpr::IfChain { branches, else_body, .. } => {
                else_body.as_ref().is_some_and(|eb| eb.last().is_some_and(|s| s.is_owned_rvalue()))
                    && branches.iter().all(|(_, b)| b.last().is_some_and(|s| s.is_owned_rvalue()))
            }

            HirExpr::LocalVar { last_use, .. } => *last_use,

            // Variable, constant, and field/index accesses may alias existing storage
            // HirExpr::LocalVar { .. }
            // |
            HirExpr::GlobalConst { .. }
            | HirExpr::GetChain { .. }
            | HirExpr::SetChain { .. }
            | HirExpr::Loop { .. }
            | _ => false,
        }
    }
}
