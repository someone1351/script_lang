// #![feature(mapped_lock_guards)]
// #![allow(unused_mut)]
// #![allow(dead_code)]
// #![allow(unused_variables)]
// #![allow(unused_imports)]
// #![allow(unused_assignments)]
// #[allow(unused_parens)]

use langs::mini_lang::*;

use std::{collections::HashMap, path::{Path, PathBuf}};

use script_lang::*;

pub fn test_script<P:AsRef<Path>>(path:P,debug_compile:bool,) {

    let mut gc_scope= GcScope::new();

    let path = path.as_ref();
    let src = std::fs::read_to_string(path).unwrap();

    let compiler=Compiler::new();

    let build = compiler.compile(src.as_str(), 0, Some(path), true, );


    let lib_scope=LibScope::<()>::new_full();

    if debug_compile && build.is_ok() {
        build.as_ref().unwrap().print();
    }

    if let Err(e)=&build {
        eprintln!("In {path:?}, {}",e.msg());
        return;
    }

    //
    {
        let mut machine = Machine::new_simple(&mut gc_scope,&lib_scope,   );


        let res=machine.run_build(&build.unwrap());

        if let Err(e)=&res {
            e.eprint(None);
            machine.print_stack_trace(false);
            machine.print_stack();
        } else {
            println!("the result is {res:?}");

        }
    }

    gc_scope.mark_and_sweep().unwrap();
    // gc_scope.test();
}




fn main() {

    let start_time = std::time::Instant::now();
    test_script("scripts/mini_lang/test.script",true,);
    let time_elapsed=start_time.elapsed().as_secs_f64();
    println!("Time elapsed3: {time_elapsed:?}" ,);

}