use std::collections::HashMap;

use crate::interpreter::lib_scope::{arg::Arg, method_type::MethodType};


#[derive(Clone,)] //Default
pub struct ArgNode<X> {
    // pub arg_type : ValueType,
    pub(super)  variadic : bool,
    // pub optional : bool,
    pub(super)  children : HashMap<Arg,usize>,
    pub(super)  func:Option<MethodType<X>>,
}
impl<X> Default for ArgNode<X> {
    fn default() -> Self {
        Self { variadic: false, children: HashMap::new(), func: None }
    }
}
impl<X> std::fmt::Debug for ArgNode<X> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "ArgNode(variadic : {}, children : {:?}, func : {})",
            self.variadic,
            self.children,
            self.func.is_some(),
        )
    }
}
