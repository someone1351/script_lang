use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc, Mutex,
};

use script_lang::*;

struct DropCounter(Arc<AtomicUsize>);

impl Drop for DropCounter {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

fn make_drop_tracker() -> (Value, Arc<AtomicUsize>) {
    let drops = Arc::new(AtomicUsize::new(0));
    let val = Value::custom_unmanaged(DropCounter(drops.clone()));
    (val, drops)
}

fn run_clike2(src: &str) -> Value {
    let build_val = langs::clike2::compile(src, None).expect("clike2 compile failed");

    let mut state = MachineState::default();
    let mut gc_scope = GcScope::new();
    let lib_scope = LibScope::new_full();
    let mut machine = Machine::new_simple(&mut state, &mut gc_scope, &lib_scope);

    let status = machine.run_build(&build_val).expect("vm execution failed");
    let RunStatus::Finished(v) = status else {
        panic!("expected RunStatus::Finished, got Paused");
    };
    v
}

#[test]
fn test_captured_regular_and_variadic_params() {
    let src = r#"
        fn make_adder(base, step) {
            return fn(mult) {
                base += step;
                return base * mult;
            };
        }

        fn make_variadic_getter(prefix, rest...) {
            return fn(idx) {
                return prefix + rest[idx];
            };
        }

        var add = make_adder(10, 5);
        var a = add(2); // (10 + 5) * 2 = 30
        var b = add(3); // (15 + 5) * 3 = 60

        var get_v = make_variadic_getter(100, 7, 8, 9);
        var c = get_v(1); // 100 + 8 = 108

        a + b + c
    "#;

    let res = run_clike2(src);
    assert_eq!(res.get_int(), Some(198));
}

#[test]
fn test_tail_calls_across_disjoint_env_components() {
    // `abc` captures only component 0 (`def`), while `def` captures only component 1 (`x`).
    // Verifies tail-call frame reuse truncates `state.envs` cleanly and indexes `env_ind = 0` in `def`.
    let src = r#"
        fn abc(n) {
            if n <= 0 {
                return def();
            }
            return abc(n - 1);
        }
        var x = 42;
        fn def() {
            return x;
        }
        abc(5)
    "#;

    let res = run_clike2(src);
    assert_eq!(res.get_int(), Some(42));
}

#[test]
fn test_disjoint_closures_in_same_scope_drop_independently() {
    let (res_a, drops_a) = make_drop_tracker();
    let (res_b, drops_b) = make_drop_tracker();

    // `keep_a` captures only `a` (plus itself recursively, testing weak cycle-breaking on `EnvRef`).
    // `drop_b` captures only `b`.
    // When `drop_b` is overwritten with `nil`, `b`'s Env component must drop immediately
    // even though `keep_a` from the exact same scope is still returned and alive.
    let src = r#"
        fn make_pair(res_a, res_b) {
            var a = res_a;
            var b = res_b;

            fn keep_a(n) {
                if n <= 0 {
                    return a;
                }
                return keep_a(n - 1);
            }

            fn drop_b() {
                return b;
            }

            var tmp = drop_b;
            tmp = nil;
            drop_b = nil;

            return keep_a;
        }

        var survivor = make_pair(make_a(), make_b());
        survivor(2)
    "#;

    let build_val = langs::clike2::compile(src, None).expect("clike2 compile failed");
    let mut state = MachineState::default();
    let mut gc_scope = GcScope::new();
    let mut lib_scope = LibScope::new_full();

    // Hand ownership of `res_a` and `res_b` to the VM once so `lib_scope` retains no reference.
    let slot_a = Mutex::new(Some(res_a));
    let slot_b = Mutex::new(Some(res_b));
    lib_scope
        .method("make_a", move |_| Ok(slot_a.lock().unwrap().take().unwrap()))
        .end();
    lib_scope
        .method("make_b", move |_| Ok(slot_b.lock().unwrap().take().unwrap()))
        .end();

    {
        let mut machine = Machine::new_simple(&mut state, &mut gc_scope, &lib_scope);

        let status = machine.run_build(&build_val).expect("vm execution failed");
        assert!(matches!(status, RunStatus::Finished(_)));

        // `b` is in its own connected component and `drop_b` was cleared inside `make_pair`,
        // so `res_b` must already be dropped while `survivor` (`keep_a`) is still alive.
        assert_eq!(
            drops_b.load(Ordering::SeqCst),
            1,
            "disjoint closure component B was retained by closure A"
        );
        assert_eq!(
            drops_a.load(Ordering::SeqCst),
            0,
            "component A should still be alive while survivor is retained"
        );
    }

    // Dropping `state` drops `survivor` (`keep_a`), verifying the self-referential EnvRef was downgraded to Weak.
    drop(state);
    gc_scope.mark_and_sweep().unwrap();
    assert_eq!(
        drops_a.load(Ordering::SeqCst),
        1,
        "self-recursive closure A leaked due to strong Env cycle"
    );
}

#[test]
fn test_three_level_nested_closures_transitive_capture() {
    let (res_grandparent, drops_gp) = make_drop_tracker();
    let (res_unused, drops_unused) = make_drop_tracker();

    // `level1` declares `gp_val` and `unused_val`.
    // `level2` captures nothing directly, but `level3` inside `level2` captures `gp_val` and `counter`.
    // Ensures `level2` forwards those Env components to `level3` while `unused_val`
    // is never captured and drops immediately when `level1` returns.
    let src = r#"
        fn level1(gp, unused) {
            var gp_val = gp;
            var unused_val = unused;
            var counter = 10;

            fn level2(offset) {
                return fn(mult) {
                    counter += offset;
                    return [gp_val, counter * mult];
                };
            }

            return level2(5);
        }

        var leaf = level1(make_gp(), make_unused());
        var pair = leaf(3); // (10 + 5) * 3 = 45
        pair[1]
    "#;

    let build_val = langs::clike2::compile(src, None).expect("clike2 compile failed");
    let mut state = MachineState::default();
    let mut gc_scope = GcScope::new();
    let mut lib_scope = LibScope::new_full();

    let slot_gp = Mutex::new(Some(res_grandparent));
    let slot_unused = Mutex::new(Some(res_unused));
    lib_scope
        .method("make_gp", move |_| Ok(slot_gp.lock().unwrap().take().unwrap()))
        .end();
    lib_scope
        .method("make_unused", move |_| {
            Ok(slot_unused.lock().unwrap().take().unwrap())
        })
        .end();

    {
        let mut machine = Machine::new_simple(&mut state, &mut gc_scope, &lib_scope);
        let status = machine.run_build(&build_val).expect("vm execution failed");
        let RunStatus::Finished(v) = status else {
            panic!("expected RunStatus::Finished, got Paused");
        };
        assert_eq!(v.get_int(), Some(45));
        assert_eq!(drops_unused.load(Ordering::SeqCst), 1);
        assert_eq!(drops_gp.load(Ordering::SeqCst), 0);
    }

    drop(state);
    gc_scope.mark_and_sweep().unwrap();
    assert_eq!(drops_gp.load(Ordering::SeqCst), 1);
}

#[test]
fn test_loop_scoped_captures_distinct_envs() {
    let (res_iter0, drops_iter0) = make_drop_tracker();
    let (res_iter1, drops_iter1) = make_drop_tracker();

    // Each loop iteration creates its own `Env` component for `idx` and `item`.
    // Overwriting `fns[0]` drops iteration 0's `Env` while `fns[1]` retains iteration 1's `Env`.
    let src = r#"

        var fns = [];

        for i in 0..2 {
            var idx = i;
            var item = make_item(i);
            fns.push(fn() {
                return [idx, item];
            });
        }

        fns[0] = nil;

        var second = fns[1]();
        second[0]
    "#;

    let build_val = langs::clike2::compile(src, None).expect("clike2 compile failed");
    let mut state = MachineState::default();
    let mut gc_scope = GcScope::new();
    let mut lib_scope = LibScope::new_full();

    let slot_0 = Mutex::new(Some(res_iter0));
    let slot_1 = Mutex::new(Some(res_iter1));
    lib_scope
        .method("make_item", move |ctx| {
            let idx = ctx.param(0).get_int().unwrap();
            if idx == 0 {
                Ok(slot_0.lock().unwrap().take().unwrap())
            } else {
                Ok(slot_1.lock().unwrap().take().unwrap())
            }
        }).int().end();


    {
        let mut machine = Machine::new_simple(&mut state, &mut gc_scope, &lib_scope);
        let status = machine.run_build(&build_val).expect("vm execution failed");
        let RunStatus::Finished(v) = status else {
            panic!("expected RunStatus::Finished, got Paused");
        };
        assert_eq!(v.get_int(), Some(1));
        assert_eq!(drops_iter0.load(Ordering::SeqCst), 1);
        assert_eq!(drops_iter1.load(Ordering::SeqCst), 0);
    }

    drop(state);
    gc_scope.mark_and_sweep().unwrap();
    assert_eq!(drops_iter1.load(Ordering::SeqCst), 1);
}

#[test]
fn test_mutually_recursive_closures_in_shared_component() {
    let (res_tag, drops_tag) = make_drop_tracker();

    // `is_even` and `is_odd` mutually capture each other and `tag` in the same connected component,
    // creating a mutual cycle in their shared `Env` that must downgrade to Weak and drop cleanly.
    let src = r#"
        fn make_parity(t) {
            var tag = t;
            fn is_even(n) {
                if n == 0 { return [true, tag]; }
                return is_odd(n - 1);
            }
            fn is_odd(n) {
                if n == 0 { return [false, tag]; }
                return is_even(n - 1);
            }
            return [is_even, is_odd];
        }

        var p = make_parity(make_tag());
        p[0](6)[0] && p[1](7)[0] && !p[0](5)[0]
    "#;

    let build_val = langs::clike2::compile(src, None).expect("clike2 compile failed");
    let mut state = MachineState::default();
    let mut gc_scope = GcScope::new();
    let mut lib_scope = LibScope::new_full();

    let slot_tag = Mutex::new(Some(res_tag));

    lib_scope
        .method("make_tag", move |_| {
            Ok(slot_tag.lock().unwrap().take().unwrap())
        })
        .end();
    {
        let mut machine = Machine::new_simple(&mut state, &mut gc_scope, &lib_scope);
        let status = machine.run_build(&build_val).expect("vm execution failed");
        let RunStatus::Finished(v) = status else {
            panic!("expected RunStatus::Finished, got Paused");
        };
        assert_eq!(v.get_bool(), Some(true));
        assert_eq!(drops_tag.load(Ordering::SeqCst), 0);
    }
    drop(state);
    gc_scope.mark_and_sweep().unwrap();
    assert_eq!(
        drops_tag.load(Ordering::SeqCst),
        1,
        "mutually recursive closures leaked due to strong Env cycle"
    );
}
