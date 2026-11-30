use crate::interpreter::lib_scope::{arg::Arg, MethodType};


#[derive(Clone)]
pub struct Method<X> {
    pub method_type:MethodType<X>,
    pub args_path:Vec<Arg>,
}
