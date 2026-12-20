// use super::super::super::common::*;

// use crate::Custom;
// use crate::GcTraversable;

// use crate::func_builder::compile_func;
// use crate::func_builder::FuncCompileError;
// use crate::BuildT;
use crate::CoreType;

// pub use crate::custom_type::*;
// use super::super::data::*;
// use super::super::func_context::*;
use super::super::value::*;
// use super::super::error::*;
use super::super::lib_scope::*;
// use super::utils::*;
// use super::super::gc_scope::*;

type Array=Vec<Value>;

// impl Into<Value> for Array {
//     fn into(self) -> Value {
//         Value::custom_managed(data, gc_scope)
//     }
// }

// #[derive(Clone)]
// pub struct Array(pub Vec<Value>);

impl GcTraversable for Array {
    fn traverser<'a>(&'a self) -> Box<dyn Iterator<Item=GcValue>+'a> {
        Box::new(self.iter().filter_map(|v|v.gc_value()))
    }
}





// fn custom_array_each(mut context:FuncContext2) -> Result<Value,MachineError> {
//     //0 array, 1 func

//     let array=context.param(0).as_custom();
//     let func = context.param(1);
//     let len = array.with_data_mut(|x:&mut Array|Ok(x.len()))?;

//     for i in 0 .. len {
//         let val=context.param(0).as_custom().with_data_mut(|x:&mut Array|{
//             Ok(x.get(i).unwrap().clone())
//         })?;

//         context.call_value(&func, [val,Value::int(i)])?;
//     }

//     Ok(Value::Void)
// }

// fn custom_array_map(mut context:FuncContext2) -> Result<Value,MachineError> {
//     //0 array, 1 func

//     let array=context.param(0).as_custom();
//     let func = context.param(1);
//     let len = array.with_data_mut(|x:&mut Array|Ok(x.len()))?;

//     let mut outputs = Vec::new();

//     for i in 0 .. len {
//         let val=context.param(0).as_custom().with_data_mut(|x:&mut Array|{
//             Ok(x.get(i).unwrap().clone())
//         })?;

//         let output = context.call_value(&func, [val,Value::int(i)])?;

//         outputs.push(if output.is_undefined()||output.is_void() {Value::Nil}else{output});
//     }

//     // Ok(context.custom_managed_mut(Array(outputs)))
//     Ok(Value::custom_managed_mut(Array(outputs), context.gc_scope()))
// }

// fn custom_array_position(mut context:FuncContext2) -> Result<Value,MachineError> {
//     let array=context.param(0).as_custom();
//     let val = context.param(1);

//     array.with_data(|data:&mut Array|{
//         data.0.
//         if let Some(from)=calc_ind(from, data.0.len()) {
//             let to = to.and_then(|to|calc_ind(to, data.0.len())).unwrap_or(from+1);
//             let to = to.min(data.0.len());

//             for _ in from .. to {
//                 data.0.remove(from);
//             }
//         }

//         Ok(())
//     })?;

//     Ok(Value::Void)
// }
// fn custom_array_remove(context:FuncContext) -> Result<Value,MachineError> {
//     let array=context.param(0).as_custom();
//     let from = context.param(1).as_int();
//     let to = context.param(2).get_int();


//     array.with_data_mut(|data:&mut Array|{
//         if let Some(from)=calc_ind(from, data.0.len()) {
//             let to = to.and_then(|to|calc_ind(to, data.0.len())).unwrap_or(from+1);
//             let to = to.min(data.0.len());

//             for _ in from .. to {
//                 data.0.remove(from);
//             }
//         }

//         Ok(())
//     })?;

//     Ok(Value::Void)
// }

// pub fn build_array_map() -> Result<BuildT, FuncCompileError<()>> {
//     use crate::build::*;
//     compile_func(["arr", "f"], false, |b| {
//         let loc=Loc::zero();

//         b.block_start(None,loc)
//             // var out = array();
//             .call_method("array", 0,loc)
//             .decl_var("out",loc)

//             // var i = 0;
//             .result_int(0)
//             .decl_var("i",loc)

//             // var n = arr.len();
//             .get_var("arr",loc)
//             .param_push(loc)
//             .call_method("len", 1,loc)
//             .decl_var("n",loc)

//             // var res = nil; (declared outside `"loop"` so `to_block_start` doesn't re-allocate stack slots)
//             .result_nil()
//             .decl_var("res",loc)

//             // while i < n
//             .block_start(Some("loop"),loc)
//                 .get_var("n",loc)
//                 .param_push(loc)
//                 .get_var("i",loc)
//                 .param_push(loc)
//                 .call_method("lt", 2,loc)
//                 .to_block_end(JmpCond::False, 0,loc)

//                 // res = f(arr[i], i); (push args in reverse: i, then arr[i])
//                 .get_var("i",loc)
//                 .param_push(loc)

//                 .get_var("i",loc)
//                 .param_push(loc)
//                 .get_var("arr",loc)
//                 .param_push(loc)
//                 .call_method("_index", 2,loc)
//                 .param_push(loc)

//                 .get_var("f",loc)
//                 .call_result(2, None,loc)
//                 .set_var("res",loc)

//                 // if type(res) == "void" { res = nil; }
//                 .block_start(None,loc)
//                     .result_string("void",loc)
//                     .param_push(loc)
//                     .get_var("res",loc)
//                     .param_push(loc)
//                     .call_method("type", 1,loc)
//                     .param_push(loc)
//                     .call_method("eq", 2,loc)
//                     .to_block_end(JmpCond::False, 0,loc)

//                     .result_nil()
//                     .set_var("res",loc)
//                 .block_end(loc)

//                 // out.push(res) (push args in reverse: res, then out)
//                 .get_var("res",loc)
//                 .param_push(loc)
//                 .get_var("out",loc)
//                 .param_push(loc)
//                 .call_method("push", 2,loc)

//                 // i = i + 1
//                 .result_int(1)
//                 .param_push(loc)
//                 .get_var("i",loc)
//                 .param_push(loc)
//                 .call_method("add", 2,loc)
//                 .set_var("i",loc)

//                 .to_block_start(JmpCond::None, 0,loc)
//             .block_end(loc)

//             // return out
//             .get_var("out",loc)
//         .block_end(loc);
//     })
// }



pub fn register<C:CoreType>(lib_scope : &mut LibScope<C>) {
    //array(?any ...)
    lib_scope.method("array",|mut context|{
        let data=(0..context.params_num()).map(|i|context.param(i)).collect::<Vec<_>>();
        Ok(Value::custom_managed_mut(data, context.gc_scope()))
    }).optional().any().variadic_end();

    //push(array,any)
    lib_scope.method("push",|context|{
        let v=context.param(1).clone();

        context.param(0).as_custom().with_data_mut_ext(|x:&mut Array|{
            x.push(v.clone());
            Ok(v)
        })
    }).custom_mut_ref::<Array>().any().end();

    //pop(array)
    lib_scope.method("pop",|context|{
        context.param(0).as_custom().with_data_mut_ext(|x:&mut Array|{
            Ok(x.pop().map(|x|x.clone()).unwrap_or(Value::Nil))
        })
    }).custom_mut_ref::<Array>().end();

    //extend(array,array)
    lib_scope.method("extend",|context|{
        // let other=context.param(1).as_custom().with_data_ref_ret(|y:&Array|y.clone())?;
        let other:Array = context.param(1).as_custom().data_clone()?;

        context.param(0).as_custom().with_data_mut_ext(move |x:&mut Array|{
            x.extend(other.iter().map(|z|z.clone()));
            Ok(Value::Void)
        })
    }).custom_mut_ref::<Array>().custom_mut_ref::<Array>().end();

    //len(array)
    lib_scope.method("len",|context|{
        context.param(0).as_custom().with_data_ref_ext(|x:&Array|Ok(Value::int(x.len())))
    }).custom_ref::<Array>().end();

    //is_empty(array)
    lib_scope.method("is_empty",|context|{
        context.param(0).as_custom().with_data_ref_ext(|x:&Array|Ok(Value::Bool(x.is_empty())))
    }).custom_ref::<Array>().end();

    //get_field(array,int)
    lib_scope.methods(["_field","_index"],|context|{

        context.param(0).as_custom().with_data_ref_ext(|x:&Array|{
            let index=context.param(1).as_index(x.len());
            let v=index.map(|i|x.get(i).unwrap()).cloned().unwrap_or(Value::Nil);
            Ok(v)

            // Ok(calc_ind(context.param(1).as_int(),x.len()).and_then(|i|x.get(i)).cloned().unwrap_or(Value::Nil))
        })
    }).custom_ref::<Array>().int().end();

    //set_field(array,int,any)
    lib_scope.methods(["_field","_index"],|context|{
        let ind=context.param(1).as_int();
        let val=context.param(2);
        let array=context.param(0);

        array.as_custom().with_data_mut_ext(|x:&mut Array|{
            if x.len()==0 {
                return Err(context.error(format!("Array len is 0.")));
            }


            let Some(i)=
                context.param(1).as_index(x.len())
                // calc_ind(ind,x.len())
            else {
                return Err(context.error(format!("Invalid index to array: {:?}",ind)));
            };

            *x.get_mut(i).unwrap()=val.clone();

            Ok(Value::Void)
        })
    }).custom_mut_ref::<Array>().int().any().end();

    //type(array)
    lib_scope.method("type",|_|{
        Ok(Value::string("Array"))
    }).custom_ref::<Array>().end();

    //string(array)
    lib_scope.method("string",|mut context|{
        // let res=
        context.param(0).as_custom().with_data_ref_ext(|data:& Array|{
            let mut output = Vec::new();
            for v in data.iter() {
                // let y=context.try_call_method("type", [x.clone()])?.map(|x|x.as_string()).unwrap_or(x.type_string());

                let y = if v.is_custom_any() {
                    context.try_call_method("type", [v.clone()])?.map(|v|v.as_string()).unwrap_or(v.as_string())
                } else {
                    v.as_string()
                };

                output.push(y);
            }
            Ok(Value::string(format!("Array({})",output.join(","))))
            // Ok(data.iter().map(|x|{


            //     // if x.is_custom::<Array>() {
            //     //     "Array(_)".to_string()
            //     // } else {
            //     //     context.value_to_string(x).unwrap_or("_".to_string())

            //     // }

            // }).collect::<Vec<_>>().join(","))
        })

        // match res {
        //     Ok(x)=>Ok(Value::string(format!("Array({x})",))),
        //     // Err(MachineError{error_type:MachineErrorType::CustomDataBorrowMutError,..}) => Ok(Value::String(StringT::new("Array(_)"))),
        //     Err(x)=>Err(x),
        // }
    }).custom_ref::<Array>().end();

    //clone(array)
    lib_scope.method("clone",|mut context|{
        let param=context.param(0);
        let data: Array= param.as_custom().data_clone()?;

        if param.is_mut() {
            if param.is_managed() {
                Ok(Value::custom_managed_mut(data, context.gc_scope()))
            } else {
                Ok(Value::custom_unmanaged_mut(data))
            }
        } else {
            if param.is_managed() {
                Ok(Value::custom_managed(data, context.gc_scope()))
            } else {
                Ok(Value::custom_unmanaged(data))
            }
        }
    }).custom_ref::<Array>().end();

    //clear(array)
    lib_scope.method("clear",|context|{
        context.param(0).as_custom().with_data_mut_ext(|data:&mut Array|{
            data.clear();
            Ok(Value::Void)
        })
    }).custom_mut_ref::<Array>().end();

    // lib_scope.method("remove",|mut context|{})
    //     .custom_ref::<Array>()
    //     .int()
    //     .optional()
    //     .int()
    //     .end();

    // lib_scope.method("is_array",|mut context|{})
    //     .custom_ref::<Array>()
    //     .end();

    // lib_scope.method("is_array",|mut context|{})
    //     .any()
    //     .end();

    // lib_scope.method("each",custom_array_each)
    //     .custom_ref::<Array>()
    //     .func()
    //     .end();

    // lib_scope.method("map",custom_array_map)
    //     .custom_ref::<Array>()
    //     .func()
    //     .end();

// // build_array_map().unwrap().print();
//     lib_scope.method_build("map", build_array_map().unwrap())
//         .custom_ref::<Array>()
//         .func()
//         .end();

    // lib_scope.method("map", |context|{
    //     Ok(Value::int(3))
    // })
    //     .custom_ref::<Array>()
    //     .func()
    //     .end();
}