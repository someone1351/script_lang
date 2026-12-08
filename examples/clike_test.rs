// #![feature(mapped_lock_guards)]
// #![allow(unused_mut)]
// #![allow(dead_code)]
// #![allow(unused_variables)]
// #![allow(unused_imports)]
// #![allow(unused_assignments)]
// #[allow(unused_parens)]

// use langs::clike::compiler::*;

use std::{collections::{HashMap, HashSet, VecDeque}, path::{Path, PathBuf}};

use script_lang::BuildT;
use script_lang::*;


pub struct Builds {
    pub main: BuildT,
    pub includes: HashMap<PathBuf, BuildT>,
}


pub fn compile_file1(
    script_dir: &Path,
    rel_path: &Path,
    debug_compile: bool,
    use_new_compiler: bool,
) -> Option<BuildT> {
    let disk_path = script_dir.join(rel_path);
    let src = match std::fs::read_to_string(&disk_path) {
        Ok(src) => src,
        Err(e) => {
            eprintln!("Failed to read {disk_path:?}: {e}");
            return None;
        }
    };

    if !use_new_compiler {
        let compiler = langs::clike1::compiler::Compiler::new();
        match compiler.compile(src.as_str(), 0, Some(rel_path), true) {
            Ok(b) => {
                if debug_compile {
                    b.print();
                }
                Some(b)
            }
            Err(e) => {
                eprintln!("In {rel_path:?}, {}", e.msg());
                None
            }
        }
    } else {
        match langs::clike2::compile(src.as_str(), Some(rel_path)) {
            Ok(b) => {
                if debug_compile {
                    b.print();
                }
                Some(b)
            }
            Err(e) => {
                eprintln!("In {rel_path:?}, {}", e.msg());
                None
            }
        }
    }
}

pub fn compile_file_all1<P: AsRef<Path>, Q: AsRef<Path>>(
    script_dir: P,
    entry_rel_path: Q,
    debug_compile: bool,
    use_new_compiler: bool,
) -> Option<Builds> {
    let script_dir = script_dir.as_ref();
    let entry_rel = entry_rel_path.as_ref();

    let main = compile_file1(script_dir, entry_rel, debug_compile, use_new_compiler)?;
    let main_rel = main.path.clone().unwrap_or_else(|| entry_rel.to_path_buf());

    let mut includes: HashMap<PathBuf, BuildT> = HashMap::new();
    let mut visited: HashSet<PathBuf> = HashSet::from([main_rel]);
    let mut queue: VecDeque<BuildT> = VecDeque::from([main.clone()]);

    while let Some(cur_build) = queue.pop_front() {
        for (inc_rel, _loc) in &cur_build.includes {
            if !visited.insert(inc_rel.as_ref().clone()) {
                continue;
            }

            let inc_build =
                compile_file1(script_dir, inc_rel.as_path(), debug_compile, use_new_compiler)?;
            includes.insert(inc_rel.as_ref().clone(), inc_build.clone());
            queue.push_back(inc_build);
        }
    }

    Some(Builds { main, includes })
}

pub fn compile_path1<P: AsRef<Path>>(
    path: P,
    debug_compile: bool,
    use_new_compiler: bool,
) -> Option<Builds> {
    let path = path.as_ref();
    let script_dir = path.parent().unwrap_or_else(|| Path::new(""));
    let entry_rel_path = path.file_name()?;

    let start_time = std::time::Instant::now();
    let res=compile_file_all1(script_dir, entry_rel_path, debug_compile, use_new_compiler);
    let elapsed_time=start_time.elapsed().as_secs_f64();
    if res.is_some() { println!("compile time [{use_new_compiler}]: {elapsed_time:?}" ,); }
    res
}


pub fn test_script3<P: AsRef<Path> >(path: P,debug_compile: bool, use_new_compiler:bool,) {

    let Some(builds)=compile_path1(path,debug_compile,use_new_compiler) else {return;};
    let mut gc_scope = GcScope::new();
    let lib_scope = LibScope::new_full();

    let start_time = std::time::Instant::now();
    {

        let mut machine = Machine::new_simple(&mut gc_scope, &lib_scope,   );

        machine.set_includer(|include_path: &Path| builds.includes.get(include_path).cloned());

        let res = machine.run_build(&builds.main);

        let time_elapsed=start_time.elapsed().as_secs_f64();

        if res.is_ok() {
            println!("runtime is: {time_elapsed:?}" ,);
            println!("the result is {res:?}");
        }

        if let Err(e) = &res {
            e.eprint(None);
            machine.print_stack_trace(false);
            machine.print_stack();
        }
    }

    gc_scope.mark_and_sweep().unwrap();
    // gc_scope.test();
}

// fn test_methods() {
//     let src = r#"
// var arr = array(1, 2, 3, 4);
// var s = "x";
// var sum = 0;

// for i in 0 .. 200000 {
//     // Typed methods: add(int, int), mul(int, int), lt(int, int)
//     sum = sum + (i * 2);

//     // CustomRef / CustomMutRef + trailing Any: _index(Array, int), push(Array, Any), pop(Array), len(Array)
//     var v = arr[0] + len(arr);
//     push(arr, v);
//     pop(arr);

//     // Leading / trailing Any: add(str, Any), add(Any, str), eq(Any, Any)
//     var t = s + 1;
//     var u = 1 + s;
//     var ok = (t == u);
// }

// sum
//     "#;

//     let compiler = Compiler::new();
//     let build = compiler.compile(src, 0, None, true).unwrap();
//     // build.print();

//     let lib_scope = LibScope::new_full();
//     let mut gc_scope = GcScope::new();
//     // let mut core_val = ();

//     let start = std::time::Instant::now();
//     let mut machine = Machine::new_simple(&mut gc_scope, &lib_scope, );
//     let res = machine.run_build(&build);

//     match res {
//         Ok(res) => {

//             let elapsed = start.elapsed();

//             println!("Result: {res:?} in {elapsed:.4?}");
//         }
//         Err(e) => {
//             e.eprint(None);
//             machine.print_stack_trace(false);
//             machine.print_stack();
//         }
//     }
// }


// fn test_gat2() {
//     struct MyStruct(i32);

//     // impl CoreType for MyStruct { type Core<'a> = MyStruct; }
//     // let mut lib_scope = LibScope::<MyStruct>::new_full();

//     let mut lib_scope = LibScope::<CoreVal<MyStruct>>::new_full();

//     lib_scope.method("get_val", |ctx| {
//         Ok(ctx.core().0.into())
//     }).end();

//     lib_scope.method("set_val", |mut ctx| {
//         ctx.core_mut().0 = ctx.param(0).as_int().try_into()?;
//         Ok(Value::Void)
//     }).int().end();


//     let mut gc_scope = GcScope::new();
//     let mut machine = Machine::new(&mut gc_scope, &lib_scope, MyStruct(4));
//     let res = machine.run_build(&build)?;

//     // println!("Final core: {}", machine.core().0);

// }
fn main() {

    let path=PathBuf::from("scripts/clike/test_suite.script");


    // println!("\n======= old compiler ======= ");
    // test_script3(&path,false,false);
    // println!("\n======= new compiler ======= ");
    // test_script3(&path,false,true);
    // println!("");

    test_script3("scripts/clike/test18.script",false,false);
    // // // test_script2();
    // // // test_script3("scripts/clike/test19.script",false,false);

    // test_methods();
}