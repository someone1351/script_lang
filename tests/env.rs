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
