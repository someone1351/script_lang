use std::sync::{Arc, Mutex};

use crate::{BuildVal, CoreType, FuncContext, MachineError, Value};




// pub type FuncType<X> = Arc<dyn Fn(FuncContext<X>)->Result<Value,MachineError>+'static +Send+Sync> ;
pub type FuncType<C> = Arc<dyn for<'q, 'a> Fn(FuncContext<'q, 'a, C>) -> Result<Value, MachineError> + 'static + Send + Sync>; //google says so

// pub type FuncTypeMut<X> = Arc<Mutex<dyn FnMut(FuncContext<X>)->Result<Value,MachineError> + 'static + Send + Sync>>;
pub type FuncTypeMut<C> = Arc<Mutex<dyn for<'q, 'a> FnMut(FuncContext<'q, 'a, C>) -> Result<Value, MachineError> + 'static + Send + Sync>>; //google says so

// #[derive(Clone)]
pub enum MethodType<C:CoreType> {
    Mut(FuncTypeMut<C>),
    NonMut(FuncType<C>),
    BuildFunc {
        build: BuildVal,
        // func_ind: usize,
    },
}

impl<C: CoreType> Clone for MethodType<C> {
    fn clone(&self) -> Self {
        match self {
            Self::Mut(x) => Self::Mut(x.clone()),
            Self::NonMut(x) => Self::NonMut(x.clone()),
            Self::BuildFunc { build,
                // func_ind
            } => Self::BuildFunc { build: build.clone(),
                // func_ind: *func_ind,
            },
        }
    }
}


