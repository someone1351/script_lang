
fn test_methods() {
    let src = r#"
var arr = array(1, 2, 3, 4);
var s = "x";
var sum = 0;

for i in 0 .. 200000 {
    // Typed methods: add(int, int), mul(int, int), lt(int, int)
    sum = sum + (i * 2);

    // CustomRef / CustomMutRef + trailing Any: _index(Array, int), push(Array, Any), pop(Array), len(Array)
    var v = arr[0] + len(arr);
    push(arr, v);
    pop(arr);

    // Leading / trailing Any: add(str, Any), add(Any, str), eq(Any, Any)
    var t = s + 1;
    var u = 1 + s;
    var ok = (t == u);
}

sum
    "#;

    let compiler = Compiler::new();
    let build = compiler.compile(src, 0, None, true).unwrap();
    // build.print();

    let lib_scope = LibScope::new_full();
    let mut gc_scope = GcScope::new();
    // let mut core_val = ();

    let start = std::time::Instant::now();
    let mut machine = Machine::new_simple(&mut gc_scope, &lib_scope, );
    let res = machine.run_build(&build);

    match res {
        Ok(res) => {

            let elapsed = start.elapsed();

            println!("Result: {res:?} in {elapsed:.4?}");
        }
        Err(e) => {
            e.eprint(None);
            machine.print_stack_trace(false);
            machine.print_stack();
        }
    }
}


fn test_gat2() {
    struct MyStruct(i32);

    // impl CoreType for MyStruct { type Core<'a> = MyStruct; }
    // let mut lib_scope = LibScope::<MyStruct>::new_full();

    let mut lib_scope = LibScope::<CoreVal<MyStruct>>::new_full();

    lib_scope.method("get_val", |ctx| {
        Ok(ctx.core().0.into())
    }).end();

    lib_scope.method("set_val", |mut ctx| {
        ctx.core_mut().0 = ctx.param(0).as_int().try_into()?;
        Ok(Value::Void)
    }).int().end();


    let mut gc_scope = GcScope::new();
    let mut machine = Machine::new(&mut gc_scope, &lib_scope, MyStruct(4));
    let res = machine.run_build(&build)?;

    // println!("Final core: {}", machine.core().0);

}

pub fn test_closure_optimizations() {
    let src = r#"
        // 1. Zero-capture closure in a loop (should reuse cached Arc<Closure> & be unmanaged)
        var zero_caps = [];
        for i in 0..3 {
            zero_caps.push(fn(x) { x * 2 });
        }

        // 2. Captured immutable primitive (captured && !modified -> no RefVar, unmanaged closure)
        var offset = 10;
        var add_offset = fn(x) { x + offset };

        // 3. Captured immutable Dict ("method" closure pattern -> no RefVar, managed closure)
        fn make_obj() {
            var self = { a: 0 };
            self.inc = fn() { self.a += 1; self.a };
            self
        }
        var obj = make_obj();
        var obj_res = obj.inc() + obj.inc(); // 1 + 2 = 3

        // 4. Captured mutable variable (captured && modified -> RefVar, shared state)
        var count = 0;
        var next = fn() { count += 1; count };
        var count_res = next() + next(); // 1 + 2 = 3

        // 5. Loop-variable capture (clike1 for shares one mutable j RefVar across iterations)
        var loop_fns = [];
        for j in 0..3 {
            loop_fns.push(fn() { j });
        }
        var loop_res = loop_fns[0]() + loop_fns[1]() + loop_fns[2](); // 3 + 3 + 3 = 9

        // 6. Shadowing outer immutable variable after closure (should NOT box outer `shadow_x` in a RefVar)
        var shadow_x = 1;
        var shadow_res = 0;
        {
            fn read_outer() { return shadow_x; }
            var shadow_x = 2;
            shadow_res = read_outer() * 10 + shadow_x; // 1 * 10 + 2 = 12
        }

        // 7. Mutual recursion (boxes `is_odd` in a RefVar because it is captured before declaration)
        fn is_even(n) {
            if n == 0 { return true; }
            return is_odd(n - 1);
        }
        fn is_odd(n) {
            if n == 0 { return false; }
            return is_even(n - 1);
        }
        var mutual_res = is_even(10);

        {
            zero_caps: zero_caps,
            add_offset: add_offset,
            add_offset_res: add_offset(5),
            obj_res: obj_res,
            count_res: count_res,
            loop_res: loop_res,
            shadow_res: shadow_res,
            mutual_res: mutual_res,
        }
    "#;

    // let compiler = langs::clike1::compiler::Compiler::new();
    // let build = compiler.compile(src, 0, None, true).expect("compile failed");
    let build=langs::clike2::compile(src, None).expect("compile failed");
    // build.print();

    let ref_count = build
        .instructions
        .iter()
        .filter(|i| matches!(i, Instruction::MakeStackVarRef { .. }))
        .count();
    assert_eq!(
        ref_count, 3,
        "Expected 3 MakeStackVarRef instructions (count, j, is_odd), found {ref_count}"
    );

    let mut gc_scope = GcScope::new();
    let lib_scope = LibScope::new_full();
    {
        let mut state=MachineState::default();
        let mut machine = Machine::new_simple(&mut state,&mut gc_scope, &lib_scope);
        let RunStatus::Finished(res) = machine.run_build(&build).expect("runtime failed") else {panic!("");};

        let dict = res.as_custom().data_clone::<Dict>().unwrap();
        let get = |k: &str| dict.0.get(&libs::dict::ValueKey::String(k.into())).unwrap().clone();

        assert_eq!(get("add_offset_res").as_int(), 15.into());
        assert_eq!(get("obj_res").as_int(), 3.into());
        assert_eq!(get("count_res").as_int(), 3.into());
        assert_eq!(get("loop_res").as_int(), 9.into());
        assert_eq!(get("shadow_res").as_int(), 12.into());
        assert_eq!(get("mutual_res").as_bool(), true);

        let zero_caps = get("zero_caps").as_custom().data_clone::<Vec<Value>>().unwrap();
        assert_eq!(zero_caps.len(), 3);
        assert!(!zero_caps[0].is_managed(), "zero-capture closure should be unmanaged");
        let ptr0 = zero_caps[0]
            .as_custom()
            .with_data_ref_ret(|c: &Closure| c as *const Closure as usize)
            .unwrap();
        let ptr1 = zero_caps[1]
            .as_custom()
            .with_data_ref_ret(|c: &Closure| c as *const Closure as usize)
            .unwrap();
        assert_eq!(ptr0, ptr1, "zero-capture closures in a loop should share the cached instance");

        let add_offset = get("add_offset");
        assert!(
            !add_offset.is_managed(),
            "closure capturing only an immutable int should be unmanaged"
        );
    }
    gc_scope.mark_and_sweep().unwrap();
    println!("All closure optimization assertions passed!");
}
