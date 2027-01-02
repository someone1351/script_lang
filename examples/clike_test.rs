// #![feature(mapped_lock_guards)]
// #![allow(unused_mut)]
// #![allow(dead_code)]
// #![allow(unused_variables)]
// #![allow(unused_imports)]
// #![allow(unused_assignments)]
// #[allow(unused_parens)]

// use langs::clike::compiler::*;

use std::{collections::{HashMap, HashSet, VecDeque}, path::{Path, PathBuf}};

use script_lang::BuildVal;
use script_lang::*;


pub struct Builds {
    pub main: BuildVal,
    pub includes: HashMap<PathBuf, BuildVal>,
}


pub fn compile_file1(
    script_dir: &Path,
    rel_path: &Path,
    debug_compile: bool,
    // use_new_compiler: bool,
) -> Option<BuildVal> {
    let disk_path = script_dir.join(rel_path);
    let src = match std::fs::read_to_string(&disk_path) {
        Ok(src) => src,
        Err(e) => {
            eprintln!("Failed to read {disk_path:?}: {e}");
            return None;
        }
    };

    // if !use_new_compiler {
    //     let compiler = langs::clike1::compiler::Compiler::new();
    //     match compiler.compile(src.as_str(), 0, Some(rel_path), true) {
    //         Ok(b) => {
    //             if debug_compile {
    //                 b.print();
    //             }
    //             Some(b)
    //         }
    //         Err(e) => {
    //             eprintln!("In {rel_path:?}, {}", e.msg());
    //             None
    //         }
    //     }
    // } else
    {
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
    // use_new_compiler: bool,
) -> Option<Builds> {
    let script_dir = script_dir.as_ref();
    let entry_rel = entry_rel_path.as_ref();

    let main = compile_file1(script_dir, entry_rel, debug_compile,  )?;
    let main_rel = main.path.clone().unwrap_or_else(|| entry_rel.to_path_buf());

    let mut includes: HashMap<PathBuf, BuildVal> = HashMap::new();
    let mut visited: HashSet<PathBuf> = HashSet::from([main_rel]);
    let mut queue: VecDeque<BuildVal> = VecDeque::from([main.clone()]);

    while let Some(cur_build) = queue.pop_front() {
        for (inc_rel, _loc) in &cur_build.includes {
            if !visited.insert(inc_rel.as_ref().clone()) {
                continue;
            }

            let inc_build =
                compile_file1(script_dir, inc_rel.as_path(), debug_compile,  )?;
            includes.insert(inc_rel.as_ref().clone(), inc_build.clone());
            queue.push_back(inc_build);
        }
    }

    Some(Builds { main, includes })
}

pub fn compile_path1<P: AsRef<Path>>(
    path: P,
    debug_compile: bool,
    // use_new_compiler: bool,
) -> Option<Builds> {
    let path = path.as_ref();
    let script_dir = path.parent().unwrap_or_else(|| Path::new(""));
    let entry_rel_path = path.file_name()?;

    let start_time = std::time::Instant::now();
    let res=compile_file_all1(script_dir, entry_rel_path, debug_compile,  );
    let elapsed_time=start_time.elapsed().as_secs_f64();
    if res.is_some() { println!("compile time: {elapsed_time:?}" ,); }
    res
}


pub fn test_script3<P: AsRef<Path> >(path: P,debug_compile: bool,  ) {

    let Some(builds)=compile_path1(path,debug_compile,) else {return;};
    let mut gc_scope = GcScope::new();
    let mut lib_scope = LibScope::new_full();
    lib_scope.insert_constant("myconst", Value::custom_unmanaged_mut(Dict::default()));

    let start_time = std::time::Instant::now();
    {

        let mut state=MachineState::default();
        let mut machine = Machine::new_simple(&mut state,&mut gc_scope, &lib_scope,   );

        machine.set_includer(|include_path: &Path| builds.includes.get(include_path).cloned());

        let res = machine.run_build(&builds.main);

        let time_elapsed=start_time.elapsed().as_secs_f64();
        println!("runtime is: {time_elapsed:?}" ,);

        match res {
            Ok(RunStatus::Finished(v)) => {
                // let v=machine.call_method("string", [v]);//.unwrap().as_val().unwrap().as_string();
                println!("the result is {v:?}");
            }
            Ok(RunStatus::Paused) => {
                println!("the result is paused");
            }
            Err(e) => {
                e.eprint(None);
                machine.print_stack_trace(false);
                machine.print_stack();
            }
        }
    }

    gc_scope.mark_and_sweep().unwrap();
    // gc_scope.test();
}


fn main() {

    // println!("");
    // test_script3("scripts/clike/test22.script",false,);
    // println!("");

    test_script3("scripts/clike/test24.script",true,);
    println!("");

    // test_methods();
    // test_closure_optimizations();
}