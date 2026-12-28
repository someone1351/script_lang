use crate::Loc;

#[derive(Debug, Clone)]
pub enum FormatFieldType<'t> {
    Index(i64),
    Name(&'t str),
}
// Attach
// spec: FormatSpec<'t> /
// spec: FormatSpec<'a>
// to
// FormatPlaceholder::Positional,
// FormatPlaceholder::Var,

// FormatArg::Positional, and
// FormatArg::Var.

#[derive(Debug, Clone)]
pub enum FormatAccess<'t> {
    Field(FormatFieldType<'t>, Loc),
    Index(i64, Loc),
}

#[derive(Debug, Clone)]
pub enum FormatPlaceholder<'t> {
    Positional{loc:Loc,spec: FormatSpec<'t>,},
    Var {
        name: &'t str,
        loc: Loc,
        chain: Vec<FormatAccess<'t>>,
        spec: FormatSpec<'t>,
    },
}

#[derive(Debug, Clone)]
pub enum FormatItem<'t> {
    Text(&'t str),
    Placeholder(FormatPlaceholder<'t>),
}



//

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatAlign { Left, Center, Right } // '<' | '^' | '>'

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatSign { Plus, Minus } // '+' | '-'

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatCount<'t> {
    Integer(usize),
    Param(&'t str), // argument '$'
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatPrecision<'t> {
    Count(FormatCount<'t>),
    Star, // '*'
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FormatType {
    #[default]
    Display,     // omitted
    Debug,       // '?'
    LowerHexDbg, // 'x?'
    UpperHexDbg, // 'X?'
    Octal,       // 'o'
    LowerHex,    // 'x'
    UpperHex,    // 'X'
    Pointer,     // 'p'
    Binary,      // 'b'
    LowerExp,    // 'e'
    UpperExp,    // 'E'
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FormatSpec<'t> {
    pub fill: Option<char>,
    pub align: Option<FormatAlign>,
    pub sign: Option<FormatSign>,
    pub zero_pad: bool,
    pub width: Option<FormatCount<'t>>,
    pub precision: Option<FormatPrecision<'t>>,
    pub ty: FormatType,
}