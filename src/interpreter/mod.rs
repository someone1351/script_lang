
mod error;
// mod debug;
mod machine;

// mod gc_scope;
// mod var_scope;
mod lib_scope;

mod value;
// mod custom;
mod data;

mod func_context;
// mod mem_scope;
// mod gc;



pub use lib_scope::*;
pub mod libs;
mod core;

// pub use mem_scope::*;

pub use error::MachineError;

pub use machine::Machine;

pub use value::Value;
// pub use custom::Custom;
// pub use gc_scope::GcScope;
// pub use gc::{GcTraversable,Traverser};
// pub use var_scope::VarScope;
pub use lib_scope::LibScope;


pub use func_context::FuncContext;
pub use machine::state::MachineState;
pub use machine::RunStatus;
pub use data::*;

// pub use libs::array::Array;

pub use libs::dict::Dict;

pub use libs::math::*;
pub use core::*;
// pub use libs::fields::{default_get_field,default_set_field};
// pub use libs as interpreter_libs;

