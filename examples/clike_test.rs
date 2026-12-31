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

// pub fn test_closure_optimizations() {
//     let src = r#"
//         // 1. Zero-capture closure in a loop (should reuse cached Arc<Closure> & be unmanaged)
//         var zero_caps = [];
//         for i in 0..3 {
//             zero_caps.push(fn(x) { x * 2 });
//         }

//         // 2. Captured immutable primitive (captured && !modified -> no RefVar, unmanaged closure)
//         var offset = 10;
//         var add_offset = fn(x) { x + offset };

//         // 3. Captured immutable Dict ("method" closure pattern -> no RefVar, managed closure)
//         fn make_obj() {
//             var self = { a: 0 };
//             self.inc = fn() { self.a += 1; self.a };
//             self
//         }
//         var obj = make_obj();
//         var obj_res = obj.inc() + obj.inc(); // 1 + 2 = 3

//         // 4. Captured mutable variable (captured && modified -> RefVar, shared state)
//         var count = 0;
//         var next = fn() { count += 1; count };
//         var count_res = next() + next(); // 1 + 2 = 3

//         // 5. Loop-variable capture (clike1 for shares one mutable j RefVar across iterations)
//         var loop_fns = [];
//         for j in 0..3 {
//             loop_fns.push(fn() { j });
//         }
//         var loop_res = loop_fns[0]() + loop_fns[1]() + loop_fns[2](); // 3 + 3 + 3 = 9

//         // 6. Shadowing outer immutable variable after closure (should NOT box outer `shadow_x` in a RefVar)
//         var shadow_x = 1;
//         var shadow_res = 0;
//         {
//             fn read_outer() { return shadow_x; }
//             var shadow_x = 2;
//             shadow_res = read_outer() * 10 + shadow_x; // 1 * 10 + 2 = 12
//         }

//         // 7. Mutual recursion (boxes `is_odd` in a RefVar because it is captured before declaration)
//         fn is_even(n) {
//             if n == 0 { return true; }
//             return is_odd(n - 1);
//         }
//         fn is_odd(n) {
//             if n == 0 { return false; }
//             return is_even(n - 1);
//         }
//         var mutual_res = is_even(10);

//         {
//             zero_caps: zero_caps,
//             add_offset: add_offset,
//             add_offset_res: add_offset(5),
//             obj_res: obj_res,
//             count_res: count_res,
//             loop_res: loop_res,
//             shadow_res: shadow_res,
//             mutual_res: mutual_res,
//         }
//     "#;

//     // let compiler = langs::clike1::compiler::Compiler::new();
//     // let build = compiler.compile(src, 0, None, true).expect("compile failed");
//     let build=langs::clike2::compile(src, None).expect("compile failed");
//     // build.print();

//     let ref_count = build
//         .instructions
//         .iter()
//         .filter(|i| matches!(i, Instruction::MakeStackVarRef { .. }))
//         .count();
//     assert_eq!(
//         ref_count, 3,
//         "Expected 3 MakeStackVarRef instructions (count, j, is_odd), found {ref_count}"
//     );

//     let mut gc_scope = GcScope::new();
//     let lib_scope = LibScope::new_full();
//     {
//         let mut state=MachineState::default();
//         let mut machine = Machine::new_simple(&mut state,&mut gc_scope, &lib_scope);
//         let RunStatus::Finished(res) = machine.run_build(&build).expect("runtime failed") else {panic!("");};

//         let dict = res.as_custom().data_clone::<Dict>().unwrap();
//         let get = |k: &str| dict.0.get(&libs::dict::ValueKey::String(k.into())).unwrap().clone();

//         assert_eq!(get("add_offset_res").as_int(), 15.into());
//         assert_eq!(get("obj_res").as_int(), 3.into());
//         assert_eq!(get("count_res").as_int(), 3.into());
//         assert_eq!(get("loop_res").as_int(), 9.into());
//         assert_eq!(get("shadow_res").as_int(), 12.into());
//         assert_eq!(get("mutual_res").as_bool(), true);

//         let zero_caps = get("zero_caps").as_custom().data_clone::<Vec<Value>>().unwrap();
//         assert_eq!(zero_caps.len(), 3);
//         assert!(!zero_caps[0].is_managed(), "zero-capture closure should be unmanaged");
//         let ptr0 = zero_caps[0]
//             .as_custom()
//             .with_data_ref_ret(|c: &Closure| c as *const Closure as usize)
//             .unwrap();
//         let ptr1 = zero_caps[1]
//             .as_custom()
//             .with_data_ref_ret(|c: &Closure| c as *const Closure as usize)
//             .unwrap();
//         assert_eq!(ptr0, ptr1, "zero-capture closures in a loop should share the cached instance");

//         let add_offset = get("add_offset");
//         assert!(
//             !add_offset.is_managed(),
//             "closure capturing only an immutable int should be unmanaged"
//         );
//     }
//     gc_scope.mark_and_sweep().unwrap();
//     println!("All closure optimization assertions passed!");
// }

pub fn test_labels_and_goto() {
    let src = r#"
        // 1. `label` is now usable as a regular variable name
        var label = 0;

        // 2. Standalone label followed by newline
        start:
        label += 1;
        if label < 3 {
            goto start;
        }

        // 3. Inline label directly followed by a statement on the same line
        var inline_hit = 0;
        goto inline_target;
        inline_hit = 999;
        inline_target: inline_hit += 10;

        // 4. Chained labels (both inline and multiline)
        var chain_hit = 0;
        goto first_chain;
        first_chain:
        second_chain: third_chain: chain_hit += 5;

        // 5. Trailing label at the end of a block
        var block_res = 0;
        {
            goto block_end;
            block_res = 100;
            block_end:
        }

        {
            label: label,
            inline_hit: inline_hit,
            chain_hit: chain_hit,
            block_res: block_res,
        }
    "#;

    let build = langs::clike2::compile(src, None).expect("compile failed");
    let mut gc_scope = GcScope::new();
    let lib_scope = LibScope::new_full();
    {
        let mut state = MachineState::default();
        let mut machine = Machine::new_simple(&mut state, &mut gc_scope, &lib_scope);
        let RunStatus::Finished(res) = machine.run_build(&build).expect("runtime failed") else {
            panic!("expected finished status");
        };
        let dict = res.as_custom().data_clone::<Dict>().unwrap();
        let get = |k: &str| dict.0.get(&libs::dict::ValueKey::String(k.into())).unwrap().clone();

        assert_eq!(get("label").as_int(), 3.into());
        assert_eq!(get("inline_hit").as_int(), 10.into());
        assert_eq!(get("chain_hit").as_int(), 5.into());
        assert_eq!(get("block_res").as_int(), 0.into());
    }
    gc_scope.mark_and_sweep().unwrap();

    // 6. Ensure newline before colon is disallowed
    let bad_src = "bad_label\n: var x = 1;";
    assert!(
        langs::clike2::compile(bad_src, None).is_err(),
        "expected newline before colon to fail compilation"
    );

    println!("All label and goto assertions passed!");
}

fn main() {

    // // // test_closure_optimizations();
    println!("");
    test_labels_and_goto();
    println!("");
    test_script3("scripts/clike/test_suite.script",false,);
    // println!("");

    test_script3("scripts/clike/test23.script",false,);
    println!("");

    // test_methods();
    // test_closure_optimizations();
}