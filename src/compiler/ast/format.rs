use crate::Loc;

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