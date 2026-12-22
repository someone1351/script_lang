use crate::build::{JmpCond, Loc};
use crate::compiler::builder::{Builder, BuilderError};
use super::error::MiniErrorType;
use super::parser::{Atom, FmtPart, Stmt};

#[derive(Clone)]
pub(super) enum Node<'a> {
    EvalAtom(&'a Atom<'a>),
    EvalBlock(&'a [Stmt<'a>], Loc),
}

pub(super) type MiniBuilder<'a> = Builder<'a, Node<'a>, MiniErrorType>;
type BuildRes = Result<(), BuilderError<MiniErrorType>>;

fn b_err(loc: Loc, err: MiniErrorType) -> BuilderError<MiniErrorType> {
    BuilderError::new(loc, err)
}

fn compile_format<'a>(
    b: &mut MiniBuilder<'a>,
    parts: Option<&'a [FmtPart]>,
    args: &'a [Atom<'a>],
    loc: Loc,
) -> BuildRes {
    b.loc(loc).result_string("");

    let Some(parts) = parts else {
        for (idx, arg) in args.iter().enumerate() {
            if idx > 0 {
                b.param_push()
                    .result_string(" ")
                    .param_push()
                    .swap()
                    .call_method("add", 2);
            }
            b.param_push()
                .eval(Node::EvalAtom(arg))
                .param_push()
                .call_method("string", 1)
                .param_push()
                .swap()
                .call_method("add", 2);
        }
        return Ok(());
    };

    let mut arg_idx = 0;
    for part in parts {
        b.param_push();
        match part {
            FmtPart::Lit(s) => {
                b.result_string(s.as_str());
            }
            FmtPart::Positional => {
                let Some(arg) = args.get(arg_idx) else {
                    return Err(b_err(loc, MiniErrorType::InvalidSyntax("not enough arguments for '{}' in format")));
                };
                arg_idx += 1;
                b.eval(Node::EvalAtom(arg)).param_push().call_method("string", 1);
            }
            FmtPart::Var(var_name) => {
                b.get_var(var_name.as_str()).param_push().call_method("string", 1);
            }
        }
        b.param_push().swap().call_method("add", 2);
    }

    for extra in &args[arg_idx..] {
        b.param_push()
            .result_string(" ")
            .param_push()
            .swap()
            .call_method("add", 2)
            .param_push()
            .eval(Node::EvalAtom(extra))
            .param_push()
            .call_method("string", 1)
            .param_push()
            .swap()
            .call_method("add", 2);
    }
    Ok(())
}

fn compile_call<'a>(b: &mut MiniBuilder<'a>, name: &'a str, args: &'a [Atom<'a>], loc: Loc) -> BuildRes {
    b.loc(loc);
    if matches!(name, "print" | "println") {
        for (i, arg) in args.iter().enumerate() {
            if i > 0 {
                b.result_string(" ").param_push().call_method("stdout", 1);
            }
            b.eval(Node::EvalAtom(arg))
                .param_push()
                .call_method("string", 1)
                .param_push()
                .call_method("stdout", 1);
        }
        if name == "println" {
            b.result_string("\n").param_push().call_method("stdout", 1);
        }
        return Ok(());
    }

    if name == "call" {
        if args.is_empty() {
            return Err(b_err(loc, MiniErrorType::InvalidSyntax("usage: call(fn_expr, [args...])")));
        }
        let call_args = &args[1..];
        for arg in call_args.iter().rev() {
            b.eval(Node::EvalAtom(arg)).param_push();
        }
        b.eval(Node::EvalAtom(&args[0]))
            .loc(loc)
            .call_result(call_args.len(), None);
    } else if args.is_empty() {
        b.get_var_or_call_method(name);
    } else {
        for arg in args.iter().rev() {
            b.eval(Node::EvalAtom(arg)).param_push();
        }
        b.call(name, args.len());
    }
    Ok(())
}
fn is_prefix_op(op: &str) -> bool {
    matches!(
        op,
        "+" | "-" | "*" | "/" | "%" | "==" | "!=" | "<" | "<=" | ">" | ">=" | "!" | "&&" | "and" | "||" | "or"
    )
}

fn map_prefix_op(op: &str, arg_count: usize, loc: Loc) -> Result<&str, BuilderError<MiniErrorType>> {
    match (op, arg_count) {
        ("+", 2) => Ok("add"),
        ("-", 1) => Ok("neg"),
        ("-", 2) => Ok("sub"),
        ("*", 2) => Ok("mul"),
        ("/", 2) => Ok("div"),
        ("%", 2) => Ok("mod"),
        ("==", 2) => Ok("eq"),
        ("<", 2) => Ok("lt"),
        ("<=", 2) => Ok("le"),
        (">", 2) => Ok("gt"),
        (">=", 2) => Ok("ge"),
        ("!", 1) => Ok("not"),
        ("+" | "-" | "*" | "/" | "%" | "==" | "!=" | "<" | "<=" | ">" | ">=" | "!", _) => {
            Err(b_err(loc, MiniErrorType::InvalidSyntax("wrong number of arguments for prefix operator")))
        }
        _ => Ok(op),
    }
}

fn compile_prefix<'a>(b: &mut MiniBuilder<'a>, op: &'a str, args: &'a [Atom<'a>], loc: Loc) -> BuildRes {
    b.loc(loc);
    match op {
        "&&" | "and" | "||" | "or" => {
            if args.len() < 2 {
                return Err(b_err(loc, MiniErrorType::InvalidSyntax("and/or requires at least 2 arguments")));
            }
            let cond = if matches!(op, "||" | "or") { JmpCond::True } else { JmpCond::False };
            b.block_start(None);
            for arg in args {
                b.eval(Node::EvalAtom(arg)).to_block_end(cond, 0);
            }
            b.block_end();
            Ok(())
        }
        "!=" => {
            if args.len() != 2 {
                return Err(b_err(loc, MiniErrorType::InvalidSyntax("'!=' requires 2 arguments")));
            }
            b.eval(Node::EvalAtom(&args[1]))
                .param_push()
                .eval(Node::EvalAtom(&args[0]))
                .param_push()
                .loc(loc)
                .call_method("eq", 2)
                .param_push()
                .call_method("not", 1);
            Ok(())
        }
        _ => {
            let method = map_prefix_op(op, args.len(), loc)?;
            compile_call(b, method, args, loc)
        }
    }
}

fn parse_call_params<'a>(args: &'a [Atom<'a>]) -> Result<(Vec<&'a str>, bool), BuilderError<MiniErrorType>> {
    let mut params = Vec::new();
    let mut variadic = false;

    for atom in args {
        if variadic {
            return Err(b_err(atom.loc(), MiniErrorType::VariadicMustBeLast));
        }
        let Some((sym, loc)) = atom.as_sym() else {
            return Err(b_err(atom.loc(), MiniErrorType::ExpectedSymbol));
        };
        if sym == "..." {
            if params.is_empty() {
                return Err(b_err(loc, MiniErrorType::InvalidSyntax("expected a parameter name before '...'")));
            }
            variadic = true;
        } else if let Some(name) = sym.strip_suffix("...") {
            if name.is_empty() {
                return Err(b_err(loc, MiniErrorType::InvalidSyntax("expected a parameter name before '...'")));
            }
            params.push(name);
            variadic = true;
        } else {
            params.push(sym);
        }
    }
    Ok((params, variadic))
}
pub(super) fn compile_atom<'a>(b: &mut MiniBuilder<'a>, atom: &'a Atom<'a>) -> BuildRes {
    b.loc(atom.loc());
    match atom {
        Atom::Int(v, _) => { b.result_int(*v); }
        Atom::Float(v, _) => { b.result_float(*v); }
        Atom::Str(s, _) => { b.result_string(s.as_str()); }
        Atom::Sym(sym, _) => match *sym {
            "true" => { b.result_bool(true); }
            "false" => { b.result_bool(false); }
            "nil" => { b.result_nil(); }
            "void" => { b.result_void(); }
            name => { b.get_var(name); }
        },
        Atom::Block(stmts, loc) => {
            b.eval(Node::EvalBlock(stmts.as_slice(), *loc));
        }
        Atom::Array(items, loc) => {
            b.loc(*loc);
            for item in items.iter().rev() {
                b.eval(Node::EvalAtom(item)).param_push();
            }
            b.call_method("array", items.len());
        }
        Atom::Dict(entries, loc) => {
            b.loc(*loc);
            for (k, v) in entries.iter().rev() {
                b.eval(Node::EvalAtom(v)).param_push();
                b.eval(Node::EvalAtom(k)).param_push();
            }
            b.call_method("dict", entries.len() * 2);
        }
        Atom::Format { parts, args, loc } => {
            compile_format(b, parts.as_deref(), args.as_slice(), *loc)?;
        }
        Atom::Call { name, args, loc } => {
            if *name == "fn" {
                return Err(b_err(*loc, MiniErrorType::InvalidSyntax("lambda requires a body block: fn(params) { ... }")));
            }
            compile_call(b, name, args, *loc)?;
        }
        Atom::Prefix { op, args, loc } => {
            compile_prefix(b, op, args, *loc)?;
        }
    }
    Ok(())
}

pub(super) fn compile_block<'a>(b: &mut MiniBuilder<'a>, stmts: &'a [Stmt<'a>], loc: Loc) -> BuildRes {
    b.loc(loc).block_start(None);
    if stmts.is_empty() {
        b.result_void();
    } else {
        for stmt in stmts {
            compile_stmt(b, stmt)?;
        }
    }
    b.block_end();
    Ok(())
}
pub(super) fn compile_stmt<'a>(b: &mut MiniBuilder<'a>, stmt: &'a Stmt<'a>) -> BuildRes {
    let atoms = &stmt.atoms;
    let head = &atoms[0];
    b.loc(stmt.loc);

    if let Atom::Call { name: "fn", args, loc: call_loc } = head {
        if atoms.len() != 2 {
            return Err(b_err(stmt.loc, MiniErrorType::InvalidSyntax("usage: fn(params) {body}")));
        }
        let (body, body_loc) = atoms[1]
            .as_block()
            .ok_or_else(|| b_err(atoms[1].loc(), MiniErrorType::ExpectedBlock))?;
        let (params, variadic) = parse_call_params(args)?;

        b.loc(*call_loc)
            .func_start(params, variadic, None)
            .block_start(Some("func"))
            .eval(Node::EvalBlock(body, body_loc))
            .block_end()
            .func_end();
        return Ok(());
    }

    let Some((kw, head_loc)) = head.as_sym() else {
        if atoms.len() == 1 {
            return compile_atom(b, head);
        }
        return Err(b_err(head.loc(), MiniErrorType::InvalidSyntax("unexpected extra tokens after expression")));
    };

    match kw {
        "true" | "false" | "nil" | "void" => {
            if atoms.len() != 1 {
                return Err(b_err(atoms[1].loc(), MiniErrorType::InvalidSyntax("literal takes no arguments")));
            }
            compile_atom(b, head)?;
        }

        "var" => {
            if atoms.len() != 2 && atoms.len() != 3 {
                return Err(b_err(stmt.loc, MiniErrorType::InvalidSyntax("usage: var <name> [value]")));
            }
            let (name, name_loc) = atoms[1]
                .as_sym()
                .ok_or_else(|| b_err(atoms[1].loc(), MiniErrorType::ExpectedSymbol))?;

            b.loc(name_loc).decl_var_start(name);
            if let Some(init) = atoms.get(2) {
                b.eval(Node::EvalAtom(init));
            } else {
                b.result_nil();
            }
            b.decl_var_end();
        }

        "set" => {
            if atoms.len() != 3 {
                return Err(b_err(stmt.loc, MiniErrorType::InvalidSyntax("usage: set <name> <value>")));
            }
            let (name, name_loc) = atoms[1]
                .as_sym()
                .ok_or_else(|| b_err(atoms[1].loc(), MiniErrorType::ExpectedSymbol))?;

            b.eval(Node::EvalAtom(&atoms[2]))
                .loc(name_loc)
                .set_var(name);
        }

        "if" => {
            b.block_start(None);
            let mut i = 1;
            let mut parsed_branch = false;
            while i < atoms.len() {
                if !parsed_branch {
                    if i + 1 >= atoms.len() {
                        return Err(b_err(stmt.loc, MiniErrorType::InvalidSyntax("if requires condition and block")));
                    }
                    let (body, body_loc) = atoms[i + 1]
                        .as_block()
                        .ok_or_else(|| b_err(atoms[i + 1].loc(), MiniErrorType::ExpectedBlock))?;

                    b.block_start(None)
                        .eval(Node::EvalAtom(&atoms[i]))
                        .to_block_end(JmpCond::False, 0)
                        .eval(Node::EvalBlock(body, body_loc))
                        .to_block_end(JmpCond::None, 1)
                        .block_end();

                    parsed_branch = true;
                    i += 2;
                    continue;
                }

                let (tag, tag_loc) = atoms[i]
                    .as_sym()
                    .ok_or_else(|| b_err(atoms[i].loc(), MiniErrorType::ExpectedSymbol))?;

                match tag {
                    "elif" => {
                        if i + 2 >= atoms.len() {
                            return Err(b_err(tag_loc, MiniErrorType::InvalidSyntax("elif requires condition and block")));
                        }
                        let (body, body_loc) = atoms[i + 2]
                            .as_block()
                            .ok_or_else(|| b_err(atoms[i + 2].loc(), MiniErrorType::ExpectedBlock))?;

                        b.block_start(None)
                            .eval(Node::EvalAtom(&atoms[i + 1]))
                            .to_block_end(JmpCond::False, 0)
                            .eval(Node::EvalBlock(body, body_loc))
                            .to_block_end(JmpCond::None, 1)
                            .block_end();
                        i += 3;
                    }
                    "else" => {
                        if i + 2 != atoms.len() {
                            return Err(b_err(tag_loc, MiniErrorType::InvalidSyntax("else must be the final branch with one block")));
                        }
                        let (body, body_loc) = atoms[i + 1]
                            .as_block()
                            .ok_or_else(|| b_err(atoms[i + 1].loc(), MiniErrorType::ExpectedBlock))?;

                        b.eval(Node::EvalBlock(body, body_loc));
                        i += 2;
                    }
                    _ => return Err(b_err(tag_loc, MiniErrorType::InvalidSyntax("expected elif or else"))),
                }
            }

            if !parsed_branch {
                return Err(b_err(stmt.loc, MiniErrorType::InvalidSyntax("if requires condition and block")));
            }
            b.block_end();
        }

        "while" => {
            if atoms.len() != 3 {
                return Err(b_err(stmt.loc, MiniErrorType::InvalidSyntax("usage: while <cond> { ... }")));
            }
            let (body, body_loc) = atoms[2]
                .as_block()
                .ok_or_else(|| b_err(atoms[2].loc(), MiniErrorType::ExpectedBlock))?;

            b.block_start(Some("loop"))
                .eval_with_flags(Node::EvalAtom(&atoms[1]), [("in_loop_cond", 1)])
                .to_block_end(JmpCond::False, 0)
                .eval(Node::EvalBlock(body, body_loc))
                .to_block_start(JmpCond::None, 0)
                .block_end();
        }

        "break" => {
            if atoms.len() != 1 {
                return Err(b_err(atoms[1].loc(), MiniErrorType::InvalidSyntax("break takes no arguments")));
            }
            let skip = usize::from(b.get_flag("in_loop_cond").is_some());
            let err = b_err(head_loc, MiniErrorType::BreakNotInLoop);
            b.to_block_end_label(JmpCond::None, "loop", skip, Some(err));
        }

        "continue" => {
            if atoms.len() != 1 {
                return Err(b_err(atoms[1].loc(), MiniErrorType::InvalidSyntax("continue takes no arguments")));
            }
            let skip = usize::from(b.get_flag("in_loop_cond").is_some());
            let err = b_err(head_loc, MiniErrorType::ContinueNotInLoop);
            b.to_block_start_label(JmpCond::None, "loop", skip, Some(err));
        }

        "return" => {
            if atoms.len() > 2 {
                return Err(b_err(atoms[2].loc(), MiniErrorType::InvalidSyntax("usage: return [value]")));
            }
            if let Some(val) = atoms.get(1) {
                b.eval(Node::EvalAtom(val));
            } else {
                b.result_void();
            }
            let err = b_err(head_loc, MiniErrorType::ReturnNotInFunc);
            b.to_block_end_label(JmpCond::None, "func", 0, Some(err));
        }

        "fn" => {
            if atoms.len() != 3 {
                return Err(b_err(stmt.loc, MiniErrorType::InvalidSyntax("usage: fn name(params) {body} or fn(params) {body}")));
            }
            let Atom::Call { name, args, loc: name_loc } = &atoms[1] else {
                return Err(b_err(atoms[1].loc(), MiniErrorType::InvalidSyntax("function parameters must use parentheses: fn name(a, b) { ... }")));
            };
            let (body, body_loc) = atoms[2]
                .as_block()
                .ok_or_else(|| b_err(atoms[2].loc(), MiniErrorType::ExpectedBlock))?;
            let (params, variadic) = parse_call_params(args)?;

            b.loc(*name_loc)
                .decl_var_start(name)
                .result_nil()
                .decl_var_end()
                .func_start(params, variadic, Some(name))
                .block_start(Some("func"))
                .eval(Node::EvalBlock(body, body_loc))
                .block_end()
                .func_end()
                .set_var(name);
        }

        "include" => {
            if atoms.len() != 2 {
                return Err(b_err(stmt.loc, MiniErrorType::InvalidSyntax("usage: include \"path\"")));
            }
            let (inc_path, inc_loc) = atoms[1]
                .as_str()
                .ok_or_else(|| b_err(atoms[1].loc(), MiniErrorType::ExpectedString))?;
            b.loc(inc_loc).include(inc_path, inc_loc);
        }

        sym => {
            if atoms.len() == 1 {
                b.loc(head_loc).get_var(sym);
            } else if is_prefix_op(sym) {
                compile_prefix(b, sym, &atoms[1..], head_loc)?;
            } else {
                return Err(b_err(
                    atoms[1].loc(),
                    MiniErrorType::InvalidSyntax("calls must use parentheses: name(a, b)"),
                ));
            }
        }
    }

    Ok(())
}
