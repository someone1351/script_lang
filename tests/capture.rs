use script_lang::*;

#[test]
fn clike2_goto_closure_capture() {
    let src = r#"
var funcs = [];
var step = 0;
fn abc() { def();}

loop_start:
    var x = step;
    // var def=fn() {x}
    fn def(){x}
    funcs.push(def);
    step += 1;
    x*=2;
    if step < 3 { goto loop_start; }

[funcs[0](), funcs[1](), funcs[2]()]
"#;

    let build = langs::clike2::compile(src, None)
        .unwrap_or_else(|e| panic!("compile failed:\n{}", e.msg()));

    let mut gc_scope = GcScope::new();
    let lib_scope = LibScope::new_full();

    {
        let mut state = MachineState::default();
        let mut machine = Machine::new_simple(&mut state, &mut gc_scope, &lib_scope);

        let status = machine.run_build(&build).unwrap_or_else(|e| {
            e.eprint(None);
            machine.print_stack_trace(true);
            machine.print_stack();
            panic!("runtime error");
        });

        match status {
            RunStatus::Finished(val) => {
                let custom = val.get_custom().expect("expected Array return value");
                custom
                    .with_data_ref(|arr: &Vec<Value>| {
                        let ints: Vec<i64> = arr
                            .iter()
                            .map(|v| v.get_int().expect("expected int element"))
                            .collect();
                        assert_eq!(ints, vec![4, 4, 4]);
                    })
                    .expect("failed to downcast result to Array");
            }
            RunStatus::Paused => panic!("expected script to finish, but it paused"),
        }
    }

    gc_scope.mark_and_sweep().unwrap();
}
