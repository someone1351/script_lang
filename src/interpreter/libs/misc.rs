// use super::super::super::common::*;
// use super::super::func_context::*;
// use super::super::error::*;

use crate::CoreType;

use super::super::value::*;
use super::super::lib_scope::*;

pub fn register<C:CoreType>(lib_scope : &mut LibScope<C>) {
    //stdout(str)
    lib_scope.method("stdout", |context|{
        print!("{}",context.param(0).as_string());
        Ok(Value::Void)
    }).str().end();

    //string(any)
    lib_scope.method("string",|context|Ok(Value::string(context.param(0).as_string())))
        .any_ref()
        .end();

    //error(any?)
    lib_scope.method("error", |context|{
        let msg=if context.param(0).is_nil() {
            String::new()
        } else {
            context.param(0).as_string().to_string()
        };

        Err(context.error(msg))
    })
        .optional()
        .any_ref()
        .end();

    // //len(nil)
    // lib_scope.method("len", |_|Ok(Value::Int(0)))
    //     .nil()
    //     .end();

    //type(any)
    lib_scope.method("type",|context|Ok(Value::string(context.param(0).type_string())))
        .any_ref()
        .end();

    //is_nil(nil)
    lib_scope.method("is_nil", |_|Ok(Value::Bool(true)))
        .nil()
        .end();

    //is_nil(any)
    lib_scope.method("is_nil", |_|Ok(Value::Bool(false)))
        .any_ref()
        .end();

    //is_bool(bool)
    lib_scope.method("is_bool", |_|Ok(Value::Bool(true)))
        .bool()
        .end();

    //is_bool(any)
    lib_scope.method("is_bool", |_|Ok(Value::Bool(false)))
        .any_ref()
        .end();

    //not(any)
    lib_scope.method("not",|context|Ok(Value::Bool(!context.param(0).as_bool())))
        //.bool().or_nil().or_int()
        .any_ref()
        .end();

    //eq(any,any)
    lib_scope.method("eq",|_|Ok(Value::Bool(false)))
        .any_ref()
        .any_ref()
        .end();

    //eq(nil,any)
    lib_scope.method("eq",|context|Ok(Value::Bool(context.param(1).is_nil())))
        .nil()
        .any_ref()
        .end();

    //eq(any,nil)
    lib_scope.method("eq",|context|Ok(Value::Bool(context.param(0).is_nil())))
        .any_ref()
        .nil()
        .end();


    //is_gc_alive(custom)
    lib_scope.method("is_custom_alive", |context|{
        let x=context.param(0).as_custom();
        Ok(x.is_alive().into())
    })
        // .custom_any()
        .any_ref()
        .end();
}