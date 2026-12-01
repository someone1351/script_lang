use crate::{interpreter::lib_scope::{arg::Arg, MethodType}, CoreType};


#[derive(Clone)]
pub struct Method<C: CoreType> {
    pub method_type:MethodType<C>,
    pub args_path:Vec<Arg>,
}
