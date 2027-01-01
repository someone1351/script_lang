
// use std::any::Any;
// use std::cell::Cell;
// use std::cell::RefCell;
// use std::collections::HashMap;
// use std::collections::HashSet;
// // use std::collections::HashSet;
// // use std::marker::PhantomData;
// // use std::rc::Rc;
// use std::sync::Arc;
// use std::sync::Mutex;

// use parking_lot::Mutex;

use crate::interpreter::lib_scope::arg::Arg;
// use crate::interpreter::lib_scope::arg::Arg;
use crate::interpreter::lib_scope::method_type::MethodType;
// use crate::BuildT;
use crate::{CoreType, LibScope};

// // use super::super::common::*;
// use super::libs;
// // use super::var_scope::*;
// use super::super::value::*;
// use super::super::error::*;
// use super::super::func_context::*;
// use super::machine::*;
use super::super::data::*;

pub struct MethodInput<'m,C: CoreType> {
    pub(super) lib_scope:&'m mut LibScope<C>,
    // name:&'m str,
    // input_type:MethodInputType<'m>,
    pub(super) method_type:MethodType<C>,

    pub(super) names : Vec<&'m str>,
    pub(super) args : Vec<Vec<Arg>>,
    pub(super) optional_start : Option<usize>,
    // variadic:bool,

}

impl<'m,C: CoreType> MethodInput<'m,C> {
    pub fn optional(mut self) -> Self {
        self.optional_start=Some(self.args.len());
        // println!("opt {:?}",self.optional_start);
        self
    }
    pub fn bool(mut self) -> Self {
        self.args.push(vec![Arg::Bool]);
        self
    }
    pub fn int(mut self) -> Self {
        self.args.push(vec![Arg::Int]);
        self
    }
    pub fn float(mut self) -> Self {
        self.args.push(vec![Arg::Float]);
        self
    }
    pub fn str(mut self) -> Self {
        self.args.push(vec![Arg::String]);
        self
    }
    pub fn nil(mut self) -> Self {
        self.args.push(vec![Arg::Nil]);
        self
    }
    pub fn any(mut self) -> Self {
        self.args.push(vec![Arg::Any]);
        self
    }
    pub fn any_ref(mut self) -> Self {
        self.args.push(vec![Arg::AnyRef]);
        self
    }
    // pub fn custom_any(mut self) -> Self {
    //     self.args.push(vec![Arg::CustomAny]);
    //     self
    // }
    // pub fn custom_any_ref(mut self) -> Self {
    //     self.args.push(vec![Arg::CustomAnyRef]);
    //     self
    // }
    pub fn func(mut self) -> Self {
        self.args.push(vec![Arg::custom_ref::<Closure>()]);
        self
    }
    pub fn custom<T:'static>(mut self) -> Self {
        self.args.push(vec![Arg::custom::<T>()]);
        self
    }
    pub fn custom_ref<T:'static>(mut self) -> Self {
        self.args.push(vec![Arg::custom_ref::<T>()]);
        self
    }


    // pub fn custom_any_mut(mut self) -> Self {
    //     self.args.push(vec![Arg::CustomAnyMut]);
    //     self
    // }
    // pub fn custom_any_mut_ref(mut self) -> Self {
    //     self.args.push(vec![Arg::CustomAnyMutRef]);
    //     self
    // }
    // pub fn custom_mut<T:'static>(mut self) -> Self {
    //     self.args.push(vec![Arg::custom_mut::<T>()]);
    //     self
    // }
    pub fn custom_mut<T:'static>(mut self) -> Self {
        self.args.push(vec![Arg::custom_mut::<T>()]);
        self
    }

    pub fn or_bool(mut self) -> Self {
        self.args.last_mut().unwrap().push(Arg::Bool);
        self
    }
    pub fn or_int(mut self) -> Self {
        self.args.last_mut().unwrap().push(Arg::Int);
        self
    }
    pub fn or_float(mut self) -> Self {
        self.args.last_mut().unwrap().push(Arg::Float);
        self
    }
    pub fn or_str(mut self) -> Self {
        self.args.last_mut().unwrap().push(Arg::String);
        self
    }
    pub fn or_nil(mut self) -> Self {
        self.args.last_mut().unwrap().push(Arg::Nil);
        self
    }
    pub fn or_any(mut self) -> Self {
        self.args.last_mut().unwrap().push(Arg::Any);
        self
    }
    pub fn or_any_ref(mut self) -> Self {
        self.args.last_mut().unwrap().push(Arg::AnyRef);
        self
    }
    // pub fn or_custom_any(mut self) -> Self {
    //     self.args.last_mut().unwrap().push(Arg::CustomAny);
    //     self
    // }
    // pub fn or_custom_any_ref(mut self) -> Self {
    //     self.args.last_mut().unwrap().push(Arg::CustomAnyRef);
    //     self
    // }
    pub fn or_func(mut self) -> Self {
        self.args.last_mut().unwrap().push(Arg::custom_ref::<Closure>());
        self
    }
    pub fn or_custom<T:'static>(mut self) -> Self {
        self.args.last_mut().unwrap().push(Arg::custom::<T>());
        self
    }
    pub fn or_custom_ref<T:'static>(mut self) -> Self {
        self.args.last_mut().unwrap().push(Arg::custom_ref::<T>());
        self
    }

    // pub fn or_custom_any_mut(mut self) -> Self {
    //     self.args.last_mut().unwrap().push(Arg::CustomAnyMut);
    //     self
    // }
    // pub fn or_custom_any_mut_ref(mut self) -> Self {
    //     self.args.last_mut().unwrap().push(Arg::CustomAnyMutRef);
    //     self
    // }
    // pub fn or_custom_mut<T:'static>(mut self) -> Self {
    //     self.args.last_mut().unwrap().push(Arg::custom_mut::<T>());
    //     self
    // }
    pub fn or_custom_mut<T:'static>(mut self) -> Self {
        self.args.last_mut().unwrap().push(Arg::custom_mut::<T>());
        self
    }

    fn inner_end(mut self,variadic:bool) -> Self {
        if self.args.len() > 0 {

                //could n= arg0.len*arg1.len * .. * argn.len
                // for i in 0 ...n { convert i to positions }

                //let mut i=0;

                //i = y * w + x
                //x = i % w;
                //y = i / w;


                //i=(z * w * h) + (y * w) + x;
                //i=x + (y + (z * h))*w;
                //z = i / (w * h);
                //y = (i-(z * w * h)) / w;
                //x = (i-(z * w * h)) % w;


                //i = x + y * w + z * w * h
                //x = i % w
                //y = ( i / w ) % h
                //z = i / ( w * h )



            //
            let mut positions = vec![0;self.args.len()];

            loop {
                for i in 0 .. self.args.len()-1 {
                    if positions[i]==self.args[i].len() {
                        positions[i]=0;
                        *positions.get_mut(i+1).unwrap() +=1;
                    } else {
                        break;
                    }
                }

                if *positions.last().unwrap() == self.args.last().unwrap().len() {
                    break;
                }

                // println!("{:?}",positions.iter().map(|x|x.to_string()).collect::<String>());

                let args = positions.iter().enumerate().map(|(arg_ind,&x)|self.args
                    .get(arg_ind).unwrap().get(x).unwrap().clone()).collect::<Vec<_>>();

                // println!("args {:?}, {:?}",args,self.optional_start);

                // match self.input_type {
                //     MethodInputType::Method { name } => {
                //         self.lib_scope.inner_insert_method(name, args, self.optional_start, variadic, self.method_type.clone());

                //     }
                //     MethodInputType::FieldNamed { name } => {

                //     }
                //     MethodInputType::Field { allow_symbols } => {

                //     }
                // }

                for &n in self.names.iter() {
                    self.lib_scope.inner_insert_method(n, args.clone(), self.optional_start, variadic, self.method_type.clone());
                }
                positions[0]+=1; //what is this
            }
        } else {

            // match self.input_type {
            //     MethodInputType::Method { name } => {
            //         self.lib_scope.inner_insert_method(name, [], self.optional_start, variadic, self.method_type.clone());

            //     }
            //     MethodInputType::FieldNamed { .. } => {
            //     }
            //     MethodInputType::Field { .. } => {
            //     }
            // }

            for &n in self.names.iter() {
                self.lib_scope.inner_insert_method(
                    // self.input_type,
                    n,
                    [], self.optional_start, variadic,
                    self.method_type.clone(),
                );
            }

        }

        //
        self.args.clear();
        self.optional_start=None;
        self
    }

    pub fn end(self) -> Self {
        self.inner_end(false)
    }
    pub fn variadic_end(self) -> Self {
        self.inner_end(true)
    }

    // pub fn end_ext(self,anys_num:usize,variadic:bool,) -> Self {
    //     self.inner_end(variadic)
    // }
    // pub fn name(mut self, name:&'m str) -> Self {
    //     self.names.push(name);
    //     self
    // }
}


