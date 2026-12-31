use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use script_lang::*;

const HELPER_SUITE_SRC: &str = r#"
var helper_loaded = true;

fn is_helper_loaded() {
    helper_loaded
}

fn helper_add(a, b) {
    return a + b;
}

fn helper_make_counter(start) {
    var count = start;
    return fn(step) {
        if step == nil {
            step = 1;
        }
        count += step;
        return count;
    };
}

{helper_add, helper_make_counter, is_helper_loaded,}
"#;

const TEST_SUITE_SRC: &str = r#"

fn assert(cond, msg) {
    if !cond {
        error(format("ASSERT FAILED: {}", msg));
    }
}

// 1. Include & included globals / functions / closures
//var helper = include("helper_suite.script");
var helper = include("helper_suite.script");

//assert(helper_loaded == true, "include executed top-level code");
assert(helper.helper_add(10, 25) == 35, "included function call");

var counter = helper.helper_make_counter(100);
assert(counter(5) == 105, "included closure with arg");
assert(counter() == 106, "included closure with omitted arg -> nil");

// 2. Empty `{}` (Dict) vs `{ ... }` (Block expression)
var empty_dict = {};
assert(type(empty_dict) == "Dict", "empty {} is Dict");
assert(len(empty_dict) == 0, "empty dict len is 0");

var block_val = {
    var tmp = 20;
    tmp + 22
};
assert(block_val == 42, "block expression returns last value");

//var empty_block_via_void = { void };
//assert(type(empty_block_via_void) == "void", "block with void returns void");


// 3. Dicts, Arrays, nested field/index get & compound set chains
var cfg = {
    name: "clike2",
    1: "one",
    true: "yes",
    nil: "nothing",
    nested: {
        items: [10, 20, { score: 5 }],
    },
};
assert(cfg.name == "clike2", "dict identifier key");
assert(cfg[1] == "one", "dict int key");
assert(cfg[true] == "yes", "dict bool key");
assert(cfg[nil] == "nothing", "dict nil key");

cfg.nested.items[2].score += 15;
assert(cfg.nested.items[2].score == 20, "nested compound set chain");

cfg.nested.items[0] *= 3;
assert(cfg.nested.items[0] == 30, "array index compound set");

// 4. Operators, precedence, bitwise, and short-circuiting
assert(2 + 3 * 4 == 14, "operator precedence * over +");
assert((6 & 3) == 2 && (6 | 3) == 7 && (6 ^ 3) == 5, "bitwise &, |, ^");
assert(~0 == -1, "bitwise ~");

var side_effect = 0;
fn bump() {
    side_effect += 1;
    return true;
}
assert((true || bump()) == true && side_effect == 0, "short-circuit ||");
assert((false && bump()) == false && side_effect == 0, "short-circuit &&");

// 5. If / elif / else expressions & multi-line calls (`ate_eol` check)
fn classify(n) {
    return if n < 0 {
        "neg"
    } elif n == 0 {
        "zero"
    } else {
        "pos"
    };
}


assert(classify(-3) == "neg" && classify(0) == "zero" && classify(9) == "pos", "if/elif/else expr");


// 6. Loops: `for ..`, `for ..=`, `while`, `loop`, `break`, `continue`
var sum_excl = 0;
for i in 0 .. 5 {
    if i == 2 { continue; }
    sum_excl += i;
    //break
}

assert(sum_excl == 0 + 1 + 3 + 4, "for exclusive range + continue");

var sum_incl = 0;
for i in 1 ..= 4 {
    sum_incl += i;
}
assert(sum_incl == 10, "for inclusive range");

var w = 0;
var w_res = while w < 10 {
    w += 1;
    if w == 4 { break; }
    w * 10
};
assert(w == 4 && w_res == 30, "while loop expression + break");

// 7. Closures, variadic functions, and tail-call recursion
fn make_adder(x) {
    return fn(y) { return x + y; };
}
var add7 = make_adder(7);
assert(add7(8) == 15, "closure capture");

fn sum_all(first, rest...) {
    var total = first;
    for i in 0 .. len(rest) {
        total += rest[i];
    }
    return total;
}
assert(sum_all(1, 2, 3, 4) == 10, "variadic function");

fn tail_sum(n, acc) {
    if n <= 0 {
        return acc;
    }
    return tail_sum(n - 1, acc + 1);
}
assert(tail_sum(50000, 0) == 50000, "tail call recursion");

// 8. Labels & goto
var g = 0;
again:
g += 1;
if g < 3 {
    goto again;
}
assert(g == 3, "label and goto");

// 9. Format strings: positional `{}`, named chains `{cfg.nested.items[2].score}`, escaped `{{}}`, extra args
var formatted = format(
    "lang={cfg.name}, score={cfg.nested.items[2].score}, pos={}, braces={}",
    "ok",
    99
);
assert(
    formatted == "lang=clike2, score=20, pos=ok, braces=99",
    format("unexpected format output: {}", formatted)
);

println(
    "ALL TESTS PASSED: {}",
    formatted
)
"final_ok"

"#;

#[test]
fn clike2_test_suite() {
    let main_build = langs::clike2::compile(TEST_SUITE_SRC, Some(Path::new("test_suite.script")))
        .unwrap_or_else(|e| panic!("test_suite compile failed:\n{}", e.msg()));

    let helper_build =
        langs::clike2::compile(HELPER_SUITE_SRC, Some(Path::new("helper_suite.script")))
            .unwrap_or_else(|e| panic!("helper_suite compile failed:\n{}", e.msg()));

    let mut includes: HashMap<PathBuf, BuildVal> = HashMap::new();
    includes.insert(PathBuf::from("helper_suite.script"), helper_build);

    let mut gc_scope = GcScope::new();
    let mut lib_scope = LibScope::new_full();
    lib_scope.insert_constant("myconst", Value::custom_unmanaged_mut(Dict::default()));

    {
        let mut state = MachineState::default();
        let mut machine = Machine::new_simple(&mut state, &mut gc_scope, &lib_scope);
        machine.set_includer(|include_path: &Path| includes.get(include_path).cloned());

        let status = machine.run_build(&main_build).unwrap_or_else(|e| {
            e.eprint(None);
            machine.print_stack_trace(true);
            machine.print_stack();
            panic!("runtime error in test_suite");
        });

        match status {
            RunStatus::Finished(val) => {
                assert_eq!(val.get_string().as_deref(), Some("final_ok"));
            }
            RunStatus::Paused => panic!("expected test_suite to finish, but it paused"),
        }
    }

    gc_scope.mark_and_sweep().unwrap();
}
