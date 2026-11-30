use std::sync::{Arc, Mutex};

use crate::{BuildT, FuncContext, MachineError, Value};


pub type FuncType<X> = Arc<dyn Fn(FuncContext<X>)->Result<Value,MachineError>+'static +Send+Sync> ;
pub type FuncTypeMut<X> = Arc<Mutex<dyn FnMut(FuncContext<X>)->Result<Value,MachineError> + 'static + Send + Sync>>;

// #[derive(Clone)]
pub enum MethodType<X> {
    Mut(FuncTypeMut<X>),
    NonMut(FuncType<X>),
    BuildFunc {
        build: BuildT,
        // func_ind: usize,
    },
}

impl<X> Clone for MethodType<X> {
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


