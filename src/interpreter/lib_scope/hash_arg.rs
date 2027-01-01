

use crate::interpreter::lib_scope::arg::Arg;
use crate::Value;

// 2. Unified hash token (collapses Custom, CustomRef, and CustomMutRef into Custom(TypeId))
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum HashArg {
    Bool,
    Float,
    Int,
    String,
    Nil,
    Custom(std::any::TypeId),
    Any,
}

//google says so (all below)

impl HashArg {
    pub fn from_arg(arg: Arg) -> Self {
        match arg {
            Arg::Bool => Self::Bool,
            Arg::Float => Self::Float,
            Arg::Int => Self::Int,
            Arg::String => Self::String,
            Arg::Nil => Self::Nil,
            Arg::Custom(id) | Arg::CustomRef(id) | Arg::CustomMutRef(id) => Self::Custom(id),
            Arg::Any| Arg::AnyRef  => Self::Any,
        }
    }

    pub fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::Bool(_) => Some(Self::Bool),
            Value::Float(_) => Some(Self::Float),
            Value::Int(_) => Some(Self::Int),
            Value::String(_) => Some(Self::String),
            Value::Nil => Some(Self::Nil),
            Value::Custom(c) => Some(Self::Custom(c.type_info().id())),
            Value::Void | Value::Undefined => None,
        }
    }
}