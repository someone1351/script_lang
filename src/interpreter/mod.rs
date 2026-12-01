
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

mod param_slice;


pub use param_slice::*;
pub mod libs;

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

pub use data::*;

// pub use libs::array::Array;

pub use libs::dict::Dict;

pub use libs::math::*;

// pub use libs::fields::{default_get_field,default_set_field};
// pub use libs as interpreter_libs;


//google says so (all below)
// pub trait CoreType: 'static {
//     type Core<'a>;
// }

// impl<T: 'static> CoreType for T {
//     type Core<'a> = T;
// }


// /// Reusable wrapper for non-'static borrowed cores (e.g., `CoreRef<(&mut i32,)>`)
// pub struct CoreRef<'x, T: ?Sized>(std::marker::PhantomData<&'x mut T>);

// impl<'x, T: 'x> CoreType for CoreRef<'x, T> {
//     type Core<'a> = T;
// }

// pub trait CoreType {
//     type Core<'a>;
// }

// impl CoreType for () {
//     type Core<'a> = ();
// }


// // impl<T: 'static> CoreType for T {
// //     type Core<'a> = T;
// // }

// /// For owned `'static` core values (e.g. `LibScope<CoreVal<i32>>`)
// pub struct CoreVal<T: 'static>(std::marker::PhantomData<T>);

// impl<T: 'static> CoreType for CoreVal<T> {
//     type Core<'a> = T;
// }

// /// For borrowed non-`'static` core values (e.g. `LibScope<CoreRef<(&mut i32,)>>`)
// pub struct CoreRef<'x, T>(std::marker::PhantomData<&'x mut T>);

// impl<'x, T: 'x> CoreType for CoreRef<'x, T> {
//     type Core<'a> = T;
// }

pub trait CoreType: 'static {
    type Core<'a>;
}

impl CoreType for () {
    type Core<'a> = ();
}

// //so doesn't conflict with impl of CoreType
// impl<T: 'static> CoreType for (&'static mut T,) {
//     type Core<'a> = (&'a mut T,);
// }

impl<T: 'static> CoreType for &'static mut T {
    type Core<'a> = &'a mut T;
}

impl<T: 'static> CoreType for &'static T {
    type Core<'a> = &'a T;
}
