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

#[test]
fn test_captured_custom_data_cleanup_on_closure_release() {
    let drop_counter = Arc::new(AtomicUsize::new(0));
    let custom_val = Value::custom_unmanaged(DropCounter(drop_counter.clone()));

    let src = r#"
        fn make_worker(v) {
            var item = v;
            fn worker(n) {
                if n <= 0 {
                    check_alive();
                    return item;
                }
                return worker(n - 1);
            }
            return worker;
        }

        var w = make_worker(take_payload());
        check_alive();

        w(2);
        check_alive();

        // Clearing `w` must drop its `Env` and run `DropCounter::drop` immediately,
        // even though `worker` references itself recursively.
        w = nil;
        check_dropped();
    "#;

    let build_val = langs::clike2::compile(src, None).expect("clike2 compile failed");
    let mut state = MachineState::default();
    let mut gc_scope = GcScope::new();
    let mut lib_scope = LibScope::new_full();

    let transfer_slot = Mutex::new(Some(custom_val));
    lib_scope
        .method("take_payload", move |_| {
            Ok(transfer_slot.lock().unwrap().take().unwrap())
        })
        .end();

    let drops_while_alive = drop_counter.clone();
    lib_scope
        .method("check_alive", move |_| {
            assert_eq!(
                drops_while_alive.load(Ordering::SeqCst),
                0,
                "captured custom data dropped prematurely while closure was still alive"
            );
            Ok(Value::Nil)
        })
        .end();

    let drops_after_clear = drop_counter.clone();
    lib_scope
        .method("check_dropped", move |_| {
            assert_eq!(
                drops_after_clear.load(Ordering::SeqCst),
                1,
                "captured custom data was not dropped immediately when closure was cleared"
            );
            Ok(Value::Nil)
        })
        .end();

    {
        let mut machine = Machine::new_simple(&mut state, &mut gc_scope, &lib_scope);
        let status = machine.run_build(&build_val).expect("vm execution failed");
        assert!(matches!(status, RunStatus::Finished(_)));
    }

    drop(state);
    gc_scope.mark_and_sweep().unwrap();
    assert_eq!(drop_counter.load(Ordering::SeqCst), 1);
}
