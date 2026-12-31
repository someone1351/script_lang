

use script_lang::*;

#[test]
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