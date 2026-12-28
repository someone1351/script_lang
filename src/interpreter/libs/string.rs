// use super::super::super::common::*;

use crate::CoreType;

// use super::super::func_context::*;
use super::super::value::*;
// use super::super::error::*;
use super::super::lib_scope::*;
// use super::utils::*;

pub fn register<C:CoreType>(lib_scope : &mut LibScope<C>) {
    //len(str)
    lib_scope.method("len", |context|{
        Ok(context.param(0).as_string().chars().count().try_into()?)
    })
        .str().end();

    //contains(str,str)
    lib_scope.method("contains", |context|{
        let string=context.param(0).as_string();
        let val=context.param(1).as_string();
        Ok(string.contains(val.as_ref()).into())
    })
        .str().str().end();

    //is_string(str)
    lib_scope.method("is_string", |_|{
        Ok(true.into())
    })
        .str().end();

    //is_string(any)
    lib_scope.method("is_string", |_|{
        Ok(false.into())
    })
        .any().end()
        // .end_ext(1, false)
        ;

    //add(str,str), add(any,str), add(str,any)
    lib_scope.method("add",|context|{
        let s0=context.param(0).as_string();
        let s1=context.param(1).as_string();
        Ok(Value::string(format!("{s0}{s1}")))
    })
        .str().or_any().str().end()
        .str().str().or_any().end();

    //eq(str,str), eq(any,str), eq(str,any)
    lib_scope.method("eq",|context|{
        let s0=context.param(0).as_string();
        let s1=context.param(1).as_string();
        Ok(Value::Bool(s0.eq(&s1)))
    })
        .str().or_any().str().end()
        .str().str().or_any().end();
    //ne(str,str), eq(any,str), eq(str,any)
    lib_scope.method("ne",|context|{
        let s0=context.param(0).as_string();
        let s1=context.param(1).as_string();
        Ok(s0.ne(&s1).into())
    })
        .str().or_any().str().end()
        .str().str().or_any().end();
    //string(str)
    lib_scope.method("string",|context|{
        Ok(context.param(0).clone())
    })
        .str().end();

    //repeat(str,int)
    lib_scope.method("repeat",|context|{
        let s=context.param(0).as_string();
        let r: usize=context.param(1).as_int().try_into()?;
        Ok(Value::string(s.repeat(r)))
    }).str().int().end();

    //substr(str,int,int?)
    lib_scope.method("substr",|context|{
        let string=context.param(0).as_string();
        let str_len=string.chars().count();

        let start: usize=context.param(1).as_int().try_into()?;
        let start=start.min(str_len);

        let end: usize=if context.params_num()==2{
            str_len-start
        }else{
            let param2:usize=context.param(2).as_int().try_into()?;
            start + param2
        }.min(str_len);

        //
        // let cs=string.as_str().chars().collect::<Vec<_>>();
        let mut out=String::new();

        if start<end {
            // out=cs[start..end].iter().collect();
            out=string.chars().skip(start).take(end-start).collect();
        }

        println!("start={start}, end={end}, out={out:?}");

        //
        Ok(Value::string(out))

        // Ok(Value::string(if start>=end { "" } else { &string.as_str()[start..end] }))
    })
        .str().int().optional().int().end();

}