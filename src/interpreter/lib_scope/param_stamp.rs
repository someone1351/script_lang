use crate::{interpreter::lib_scope::hash_arg::HashArg, Value};


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParamStamp {
    arg: HashArg,
    is_mut: bool,
}

impl ParamStamp {
    pub const EMPTY: Self = Self {
        arg: HashArg::Nil,
        is_mut: false,
    };

    #[inline]
    pub fn from_value(v: &Value) -> Option<Self> {
        let arg = HashArg::from_value(v)?;
        let is_mut = matches!(v, Value::Custom(c) if c.is_mut());
        Some(Self { arg, is_mut })
    }
}