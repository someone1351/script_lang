// // #![allow(unused_variables)]
// // #![allow(unused)]

pub mod rules;
pub mod error;
pub mod tokens;
pub mod format;
pub mod tokeniser2;

use crate::builder::{Builder, BuilderError};
use crate::clike1::compiler::rules::MyGroup;
use crate::clike1::compiler::tokeniser2::{tokenise2, MyKeyword, TokenType};
use crate::clike1::compiler::tokens::Tokens;
use crate::clike1::grammar::container::WalkGroupContainer;
use crate::clike1::grammar::walker::GrammarWalker;
use crate::clike1::grammar::GrammarWalkError;
use crate::primitive_types::StringVal;
use crate::{build::*, compiler::builder};
use crate::compiler::lir;

use core::panic;
use std::path::Path;

pub use error::*;

pub struct Compiler {
}

impl Compiler {
    pub fn new() -> Self {
        Self {
        }
    }

    pub fn compile<'p,'t,>(&self,src : &'t str, version:usize, path : Option<&'p Path>, keep_src : bool, ) -> Result<BuildT,CompileError<'p,'t>> {

        // let start_time = std::time::Instant::now();
        let tokens= tokenise2(src,path)?;
        let tokens=Tokens::new(&tokens);

        // let time_elapsed=start_time.elapsed().as_secs_f64();

        // println!("tokenizer Time elapsed: {time_elapsed:?} " ,);

        // //
        let mut walker=GrammarWalker::new(tokens, rules::get_non_term,);
        // walker.set_debug(true);

        // let start_time = std::time::Instant::now();
        let result=walker.run(rules::MyNonTerm::Start);
        // let time_elapsed=start_time.elapsed().as_secs_f64();

        //
        if let Err(e)=result {
            match e {
                GrammarWalkError::FailedParse => {
                    let expecteds=walker.expects_string();

                    let error_type= if expecteds.is_empty() {
                        CompileErrorType::ParserUnexpected
                    } else {
                        CompileErrorType::ParserExpected(expecteds)
                    };

                    return Err(CompileError{path,src:Some(src),loc:walker.remaining_tokens().start_loc(),error_type});
                }
                _ => {
                    panic!("{e:?}");
                }
            }
        }

        let walk=walker.get_walk2();
        // super::grammar::utils::groups_debug_print(walk.root(),false);

        // //
        let mut builder = builder::Builder::new();
        for g in walk.root().children() {
            builder.eval(g);
        }

        //
        let mut lir = lir::Lir::new(); //true

        if let Err(e)=builder.generate_lir(&mut lir,|builder,group|{
            self.run(builder, group,)
        }) {
            return Err(CompileError{path,src:Some(src),loc:e.loc,error_type:CompileErrorType::Builder(e.error_type)});
        }

        // //
        let kept_src=if keep_src {Some(StringVal::new(src))} else {None};
        let build = match lir.compile(version, path, kept_src,) {
            Ok(x) => x,
            Err(e) => {
                return Err(CompileError{path,src:Some(src),loc:e.loc,error_type:CompileErrorType::LirVar(e.error_type)});
            }
        };

        Ok(BuildT::new(build))
    }

    pub fn run<'a,'p,'t,'g>(&self,
        builder:&mut Builder<'a,WalkGroupContainer<'g,MyGroup<'g>,Tokens<'t>>,BuilderErrorType>,
        top_group:WalkGroupContainer<'g,MyGroup<'g>,Tokens<'t>>,
    ) -> Result<(),
        BuilderError<BuilderErrorType>
        > {

        let Some(top_group_name)=&top_group.name2() else {panic!("");};

        match top_group_name.0 {
            "primitive" => {
                if let Some(p)=top_group.tokens().first() {
                    let loc=p.start_loc;

                    match &p.token_type {
                        &TokenType::Float(x) => { builder.result_float(x); },
                        &TokenType::Int(x) => { builder.result_int(x); },
                        TokenType::String(x,_) => { builder.result_string(x,loc); },
                        &TokenType::Identifier(x) => { builder.get_var(x,loc); },
                        TokenType::Keyword(MyKeyword::True) => { builder.result_bool(true); },
                        TokenType::Keyword(MyKeyword::False) => { builder.result_bool(false); },
                        TokenType::Keyword(MyKeyword::Nil) => { builder.result_nil(); },
                        TokenType::Keyword(MyKeyword::Void) => { builder.result_void(); },
                        _ => {panic!("");}
                    }
                }
            }
            "expr" => {
                builder.eval(top_group.child(0).unwrap());
            }
            "or"|"and" => {
                let cond=if top_group_name.0=="or" {JmpCond::True}else{JmpCond::False};
                let loc=top_group.tokens().start_loc();

                builder.block_start(None,loc);

                for c in top_group.children() {
                    let loc=c.tokens().start_loc();
                    builder
                        .eval(c)
                        .to_block_end(cond,0,loc)
                        ;
                }

                let loc=top_group.tokens().end_loc();
                builder.block_end(loc);
            }
            "bit_and"|"bit_xor"|"bit_or" => {
                let func=top_group_name.0;
                let mut cs=top_group.children();

                let c=cs.next().unwrap();
                let mut prev_loc=c.tokens().start_loc();
                builder.eval(c);

                while let Some((infix,c))=cs.next().map(|infix|(infix,cs.next().unwrap())) {
                    builder
                        .param_push(prev_loc)
                        .eval(c)
                        .param_push(c.tokens().start_loc())
                        .swap(c.tokens().start_loc())
                        .call_method(func, 2, infix.tokens().start_loc())
                        ;

                    prev_loc=c.tokens().start_loc();
                }
            }

            "compare" => { //"lt"|"le"|"gt"|"ge"|"eq"|"ne"
                let lhs=top_group.child(0).unwrap();
                let rhs=top_group.child(2).unwrap();
                let op = top_group.child(1).unwrap();
                let func=match op.name2().unwrap().0 {
                    "lt" => "lt",
                    "gt" => "gt",
                    "le" => "le",
                    "ge" => "ge",
                    "eq" => "eq",
                    "ne" => "ne",
                    _ => panic!(""),
                };
                builder
                    .eval(rhs)
                    .param_push(rhs.tokens().start_loc())
                    .eval(lhs)
                    .param_push(lhs.tokens().start_loc())
                    .call_method(func,2,op.tokens().start_loc())
                    ;
            }
            "factor"|"term" => {
                let mut cs=top_group.children();
                let c=cs.next().unwrap();
                let mut prev_loc=c.tokens().start_loc();

                builder.eval(c);

                while let  Some(op)= cs.next() {
                    let func=match op.name2().unwrap().0 {
                        "add" => "add",
                        "sub" => "sub",
                        "mul" => "mul",
                        "div" => "div",
                        "mod" => "mod",
                        _ => {panic!("");}
                    };

                    let c=cs.next().unwrap();

                    builder
                        .param_push(prev_loc)
                        .eval(c)
                        .param_push(c.tokens().start_loc())
                        .swap(c.tokens().start_loc())
                        .call_method(func, 2, op.tokens().start_loc())
                        ;

                    prev_loc=c.tokens().start_loc();
                }
            }

            "prefixes" => {
                let prefixes=top_group.child(0).unwrap().children();
                let val=top_group.child(1).unwrap();

                builder.eval(val);
                let mut prev_loc=val.tokens().start_loc();

                for p in prefixes.rev() {
                    let op_loc=p.tokens().start_loc();
                    let func=match p.name2().unwrap().0 {
                        "not" => "not",
                        "neg" => "neg",
                        "bit_not" => "bit_not",
                        x => panic!("{x}"),
                    };

                    builder
                        .param_push(prev_loc)
                        .call_method(func, 1, op_loc)
                        ;
                    prev_loc=op_loc;
                }
            }
            "postfixes" => {
                let val= top_group.child(0).unwrap();
                let postfixes = top_group.child(1).unwrap();

                builder.eval(val);

                //field(s), index(s), call(s)
                for x in postfixes.children() {
                    builder.eval(x);
                }
            }

            "field"|"index" => {
                let field_inner= top_group.child(0).unwrap(); //field_name|field_index|expr
                let func = match field_inner.name2().unwrap().0 {
                    "field_name"|"field_index" => "_field",
                    "expr" => "_index",
                    _ => panic!(""),
                };
                let loc = top_group.tokens().start_loc();
                let inner_loc = field_inner.tokens().start_loc();

                builder
                    .param_push(loc) //self
                    .eval(field_inner)
                    .param_push(inner_loc) //val
                    .swap(inner_loc) //todo remove
                    .call_method(func, 2, loc)
                    ;
            }
            "field_name" => {
                let loc = top_group.tokens().start_loc();
                builder
                    .result_string(top_group.tokens().identifier().unwrap(), loc);
            }
            "field_index" => {
                builder
                    .result_int(top_group.tokens().int().unwrap());
            }

            "set_var" => {
                let name= top_group.child(0).unwrap().tokens();
                let val= top_group.child(2).unwrap();
                let op=top_group.child(1).unwrap();
                let func=match op.name2().unwrap().0 {
                    "add" => "add",
                    "sub" => "sub",
                    "mul" => "mul",
                    "div" => "div",
                    "mod" => "mod",
                    "and" => "and",
                    "or" => "or",
                    "bit_and" => "bit_and",
                    "bit_or" => "bit_or",
                    "bit_xor" => "bit_xor",
                    "eq" => "",
                    _ => {panic!("");}
                    };
                let name_loc = name.start_loc();
                let op_loc = op.tokens().start_loc();

                //
                builder.eval(val);

                //
                if !func.is_empty() {
                    builder
                        .param_push(op_loc)
                        .get_var(name.identifier().unwrap(), name_loc)
                        .param_push(op_loc)
                        .call_method(func, 2, op_loc)
                        ;
                }

                //
                builder.set_var(name.identifier().unwrap(), name_loc);
            }

            "set_field"|"set_index" => {
                let postfixes = top_group.child(0).unwrap();
                let var=postfixes.child(0).unwrap();
                let field_index_calls=postfixes.child(1).unwrap();
                let op = top_group.child(1).unwrap();
                let to_expr = top_group.child(2).unwrap();
                let end_field_index = field_index_calls.child_num()-1;
                let op_loc = op.tokens().start_loc();

                //
                let last_call_chain_ind = (0..end_field_index).rev().find(|&i|{
                    let c = field_index_calls.child(i).unwrap();
                    c.name2().unwrap().0=="call_val" || c.name2().unwrap().0=="call_field"
                });

                //
                let wb_start = last_call_chain_ind.map(|i| i + 1).unwrap_or(0); //google

                //
                builder.eval(var); //self

                //every field or index or call up to wb start
                for i in 0..wb_start  { //postfixes.children()
                    builder.eval(field_index_calls.child(i).unwrap()); //use prev result, get and/or call field/ind/method
                }

                //forward write-back
                //every field or index from last call to second last field/index
                for i in wb_start..end_field_index {
                    let field=field_index_calls.child(i).unwrap();
                    let field_inner = field.child(0).unwrap();
                    let field_loc = field.tokens().start_loc();
                    let func = match field_inner.name2().unwrap().0 {
                        "field_name" | "field_index" => "_field",
                        "expr" => "_index",
                        _ => panic!(""),
                    };

                    builder
                        .param_push(field_loc) // container (for writeback set)
                        .param_push(field_loc) // container_dup (for get)

                        .eval(field_inner) //key
                        .param_push(field_loc) // key (for writeback set)
                        .param_push(field_loc) // key_dup (for get)

                        .rot_left(field_loc)
                        .call_method(func, 2, field_loc) //get, result = child_container
                        ;
                }

                //
                let end_field = field_index_calls.child(end_field_index).unwrap();
                let end_field_inner = end_field.child(0).unwrap();
                let end_field_loc = end_field.tokens().start_loc();
                let end_field_func = match end_field_inner.name2().unwrap().0 {
                    "field_name" | "field_index" => "_field",
                    "expr" => "_index",
                    _ => panic!(""),
                };

                //
                builder.param_push(end_field_loc); // target_container for setter

                //
                let op_method=match op.name2().unwrap().0 {
                    "add" => "add", "sub" => "sub", "mul" => "mul", "div" => "div", "mod" => "mod",
                    "bit_and" => "bit_and", "bit_or" => "bit_or", "bit_xor" => "bit_xor",
                    "and" => "and", "or" => "or",
                    "eq" => "", _ => {panic!("");},
                };

                //
                if !op_method.is_empty() {
                    builder.param_push(end_field_loc); // target_container_dup (for get)
                }

                //get end
                builder
                    .eval(end_field_inner) //key
                    .param_push(end_field_loc); // key, for set

                //
                if !op_method.is_empty() {
                    builder
                        .param_push(end_field_loc) // key (for get)
                        .rot_left(end_field_loc)
                        .call_method(end_field_func, 2, end_field_loc) //end_val
                        .param_push(end_field_loc); // push end_val
                }

                //to_val
                builder.eval(to_expr);

                //op method
                if !op_method.is_empty() {
                    builder
                        .param_push(op_loc) // push to_val
                        .swap(op_loc) //so in expected order
                        .call_method(op_method, 2, op_loc) // result = new to val
                        ;
                }

                //
                builder
                    .param_push(end_field_loc) //original or new to_val
                    .swap(end_field_loc) // [.., container,key,to] => [.., container,to,key]
                    .rot_left(end_field_loc) // [.., container,to,key] => [.., to,key,container]
                    .call_method(end_field_func, 3, end_field_loc); // pops 3 params, result = setter return value (Void or updated container)

                //reverse writeback
                // 4. Write-back loop for intermediate containers
                let wb_end_label = builder.new_anon_id();

                for i in (wb_start..end_field_index).rev() {
                    let field = field_index_calls.child(i).unwrap();
                    let field_inner = field.child(0).unwrap();
                    let field_loc = field.tokens().start_loc();
                    let func = match field_inner.name2().unwrap().0 {
                        "field_name" | "field_index" => "_field",
                        "expr" => "_index",
                        _ => panic!(""),
                    };
                    builder
                        .anon_goto(JmpCond::Void, wb_end_label, field_loc)
                        .param_push(field_loc)
                        .swap(field_loc)
                        .rot_left(field_loc)
                        .call_method(func, 3, field_loc);
                }

                //root var writeback
                if last_call_chain_ind.is_none() && var.name2().map(|g| g.0) == Some("primitive") {
                    if let Some(tok) = var.tokens().first() {
                        if let TokenType::Identifier(root_name) = tok.token_type {
                            builder
                                .anon_goto(JmpCond::Void, wb_end_label, tok.start_loc)
                                .set_var_ext(root_name, true, true, tok.start_loc);
                        }
                    }
                }

                //
                builder.anon_label(wb_end_label, op_loc);
            }
            "call_val" => {
                let params=top_group.child(0).unwrap();
                let self_var=builder.new_anon_id();
                let loc=top_group.tokens().start_loc();
                let end_loc=top_group.tokens().end_loc();

                builder
                    .block_start(None, loc) //todo remove

                        .decl_anon_var(self_var, loc) //todo remove

                        //
                        .eval(params)

                        //
                        .get_anon_var(self_var, loc) //todo remove, replace with push above it's decl?

                        //
                        .call_result(params.child_num(), None, loc)

                    .block_end(end_loc) //todo remove
                    ;
            }
            "call_field" => {
                let field= top_group.child(0).unwrap(); //file_name
                let field_name=field.tokens().identifier().unwrap();
                let params=top_group.child(1).unwrap();
                let self_var=builder.new_anon_id();
                let loc=top_group.tokens().start_loc();
                let end_loc=top_group.tokens().end_loc();

                builder
                    .block_start(None, loc) //todo remove

                        .decl_anon_var(self_var, loc) //todo remove

                        //
                        .block_start(None, loc)
                            //
                            .eval(params)

                            //
                            .get_anon_var(self_var, loc) //todo remove, replace with push above it's decl?
                            .param_push(loc) //self

                            //
                            .try_call_method(field_name, params.child_num()+1, loc)

                            .to_block_end(JmpCond::NotUndefined, 0, loc)

                            .eval(field) //field_name
                            .param_push(loc) //field
                            .swap(loc)

                            .call_method("_field", 2, loc)

                            .call_result(params.child_num(), //+1,
                                Some(field_name),
                                loc,
                            )
                        .block_end(end_loc)

                    .block_end(end_loc) //todo remove
                    ;
            }

            "call_func" => {
                let name= top_group.child(0).unwrap().tokens();
                let params= top_group.child(1).unwrap();
                let loc=name.start_loc();

                builder
                    .eval(params)
                    .call(name.identifier().unwrap(), params.child_num(), loc);
            }
            "params" => {
                for p in top_group.children().rev() {
                    let loc=p.tokens().start_loc();
                    builder
                        .eval(p)
                        .param_push(loc);
                }
            }
            "block" => {
                let start_loc=top_group.tokens().start_loc();
                let end_loc=top_group.tokens().end_loc();
                builder.block_start(None, start_loc);

                for x in top_group.children() {
                    builder.eval(x);
                }

                builder.block_end(end_loc);
            }
            "if" => {
                let start_loc=top_group.tokens().start_loc();
                let end_loc=top_group.tokens().end_loc();
                //
                builder.block_start(None, start_loc);

                //
                for c in top_group.children() {
                    if c.name2().unwrap().0=="cond" {
                        let cloc=c.tokens().start_loc();
                        let cend_loc=c.tokens().end_loc();
                        builder
                            .block_start(None, cloc)
                            .eval(c.child(0).unwrap())
                            .to_block_end(JmpCond::False, 0, cloc)
                            .eval(c.child(1).unwrap())
                            .to_block_end(JmpCond::None, 1, cend_loc)
                            .block_end(cend_loc);
                    } else if c.name2().unwrap().0=="else" {
                        builder.eval(c.child(0).unwrap());
                    } else {
                        panic!("");
                    }
                }

                //
                builder.block_end(end_loc);
            }
            //google
            "for" => {
                let var = top_group.child(0).unwrap().tokens().identifier().unwrap();
                let var_loc = top_group.child(0).unwrap().tokens().start_loc();
                let from = top_group.child(1).unwrap();
                let for_op = top_group.child(2).unwrap();
                let op_loc = for_op.tokens().start_loc();
                let func = match for_op.name2().unwrap().0 {
                    "to" => "lt",
                    "to_eq" => "le",
                    _ => panic!(""),
                };
                let to = top_group.child(3).unwrap();
                let body = top_group.child(4).unwrap();
                let num_var = builder.new_anon_id();
                let ret_var = builder.new_anon_id();
                let loc = top_group.tokens().start_loc();
                let end_loc = top_group.tokens().end_loc();

                builder
                    .block_start(None, loc)
                    .decl_var_start(var)
                    .eval(to)
                    .decl_anon_var(num_var, loc)
                    .result_void()
                    .decl_anon_var(ret_var, loc)
                    .eval(from)
                    .decl_var_end(var_loc)
                    .block_start(Some("loop"), loc)
                        .block_start(Some("continue"), loc) // <-- Inner block for `continue`
                            .get_anon_var(num_var, op_loc)
                            .param_push(op_loc)
                            .get_var(var, var_loc)
                            .param_push(var_loc)
                            .call_method(func, 2, op_loc)
                            .to_block_end(JmpCond::False, 1, op_loc) // Exits "loop" when condition is false
                            .result_void()
                            .eval(body)
                            .set_anon_var(ret_var, end_loc)
                        .block_end(end_loc) // <-- `continue` jumps right here!
                        .result_int(1)
                        .param_push(loc)
                        .get_var(var, var_loc)
                        .param_push(var_loc)
                        .call_method("add", 2, loc)
                        .set_var(var, var_loc)
                        .to_block_start(JmpCond::None, 0, end_loc)
                    .block_end(end_loc) // <-- `break` jumps right here!
                    .get_anon_var(ret_var, end_loc)
                .block_end(end_loc)
                ;
            }

            //google
            "while" => {
                let cond = top_group.child(0).unwrap();
                let body = top_group.child(1).unwrap();
                let ret_var = builder.new_anon_id();
                let loc = top_group.tokens().start_loc();
                let cond_loc = cond.tokens().start_loc();
                let end_loc = top_group.tokens().end_loc();

                builder
                    .block_start(None, loc)
                    .result_void()
                    .decl_anon_var(ret_var, loc)
                    .block_start(Some("loop"), loc)
                        // `cond` is inside inner "loop", but OUTSIDE inner "continue"
                        .eval_with_flags(cond, [("in_loop_cond", 1)])
                        .param_push(cond_loc)
                        .call_method("not", 1, cond_loc)
                        .to_block_end(JmpCond::True, 0, cond_loc)
                        .block_start(Some("continue"), loc) // <-- Only wraps `body`!
                            .result_void()
                            .eval(body)
                            .set_anon_var(ret_var, end_loc)
                        .block_end(end_loc)
                        .to_block_start(JmpCond::None, 0, end_loc)
                    .block_end(end_loc)
                    .get_anon_var(ret_var, end_loc)
                .block_end(end_loc)
                ;
            }
            "continue" => {
                let loc = top_group.tokens().start_loc();
                let e=BuilderError::new(loc, BuilderErrorType::ContinueNotInLoop);
                builder
                    .to_block_end_label(JmpCond::None, "continue",
                        0, // skip,
                        Some(e), loc)
                    ;
            }
            "break" => {
                let loc = top_group.tokens().start_loc();
                let e=BuilderError::new(loc, BuilderErrorType::BreakNotInLoop);
                let skip=builder.get_flag("in_loop_cond").is_some();
                let skip = if skip {1} else {0};
                builder
                    .to_block_end_label(JmpCond::None, "loop", skip, Some(e), loc);
            }
            "return" => {
                let loc = top_group.tokens().start_loc();
                if top_group.child_num()==1 {
                    builder.eval(top_group.child(0).unwrap());
                } else {
                    builder.result_void();
                }

                let e = BuilderError::new(loc, BuilderErrorType::ReturnNotInFunc);
                builder
                    .to_block_end_label(JmpCond::None, "func", 0, Some(e), loc);
            }
            "include" => {
                let v = top_group.tokens(); //.first().unwrap().get_string().unwrap();
                builder
                    .include(v.string().unwrap(), v.start_loc());
            }

            "var" => {
                let name= top_group.child(0).unwrap().tokens();
                let val= top_group.child(1);
                let mut no_writeback = false; //google

                if let Some(val)=val {
                    //google
                    let mut inner = val;

                    while inner.name2().map(|g| g.0) == Some("expr") {
                        if let Some(c) = inner.child(0) {
                            inner = c;
                        } else {
                            break;
                        }
                    }

                    no_writeback = matches!(inner.name2().map(|g| g.0), Some("dict" | "array"));

                    //
                    builder.eval(val);
                } else {
                    builder.result_nil();
                }

                builder
                    .decl_var_start_ext(name.identifier().unwrap(), no_writeback)
                    .decl_var_end(name.start_loc())
                    ;
            }

            "func" => {
                let name= top_group.child(0).unwrap().tokens();
                let name_loc=name.start_loc();
                let name=name.identifier().unwrap();

                //
                let params= top_group.child(1).unwrap().children()
                    .map(|x|x.tokens().identifier().unwrap());

                let variadic = top_group.child(2).map(|x|x.name2().unwrap().0=="variadic").unwrap_or_default();
                let body= top_group.child(3).unwrap();
                let loc=top_group.tokens().start_loc();
                let end_loc=top_group.tokens().end_loc();

                //
                builder
                    .func_start(params, variadic, Some(name), loc)
                        .block_start(Some("func"), loc)
                            .eval(body)
                        .block_end(end_loc)
                    .func_end(end_loc)
                .decl_var_start(name,)
                .decl_var_end(name_loc)
                ;

            }
            "lambda" => {

                let params= top_group.child(0).unwrap().children()
                    .map(|x|x.tokens().identifier().unwrap());
                let variadic = top_group.child(1).map(|x|x.name2().unwrap().0=="variadic").unwrap_or_default();
                let body= top_group.child(2).unwrap();
                let loc=top_group.tokens().start_loc();
                let end_loc=top_group.tokens().end_loc();

                //
                builder
                    .func_start(params, variadic, None, loc)
                        .block_start(Some("func"), loc)
                            .eval(body)
                        .block_end(end_loc)
                    .func_end(end_loc);
            }

            "array" => {
                let elements= top_group.children();
                let d_var=builder.new_anon_id();
                let loc=top_group.tokens().start_loc();
                let end_loc=top_group.tokens().end_loc();

                builder
                    .block_start(None, loc)
                    .call_method("array", 0, loc)
                    .decl_anon_var(d_var, loc)
                    ;

                for e in elements {
                    let eloc=e.tokens().start_loc();
                    builder
                        .eval(e)
                        .param_push(eloc)
                        .get_anon_var(d_var, eloc)
                        .param_push(eloc)
                        .call_method("push", 2, eloc)
                        ;
                }

                builder
                    .get_anon_var(d_var, end_loc)
                    .block_end(end_loc)
                    ;
            }

            "dict" => {
                let elements= top_group.children();
                let d_var=builder.new_anon_id();
                let loc=top_group.tokens().start_loc();
                let end_loc=top_group.tokens().end_loc();

                builder
                    .block_start(None, loc)
                    .call_method("dict", 0, loc)
                    .decl_anon_var(d_var, loc)
                    ;

                for e in elements {
                    let k=e.child(0).unwrap();
                    let v=e.child(1).unwrap();
                    let eloc=e.tokens().start_loc();
                    let kloc=k.tokens().start_loc();
                    let vloc=v.tokens().start_loc();

                    builder
                        .eval(v)
                        .param_push(vloc);

                    if k.name2().unwrap().0=="name" {
                        builder
                            .result_string(k.tokens().identifier().unwrap(), kloc);
                    } else {
                        builder.eval(k);
                    }

                    builder
                        .param_push(kloc)
                        .get_anon_var(d_var, eloc)
                        .param_push(eloc)
                        .call_method("insert", 3, eloc)
                        ;
                }

                builder
                    .get_anon_var(d_var, end_loc)
                    .block_end(end_loc)
                    ;
            }

            "println" => {
                let loc=top_group.tokens().start_loc();
                builder
                    .eval(top_group.child(0).unwrap())
                    .param_push(loc)
                    .call_method("stdout", 1, loc)

                    .result_string("\n", loc)
                    .param_push(loc)
                    .call_method("stdout", 1, loc)
                    ;

            }

            "print" => {
                let loc=top_group.tokens().start_loc();
                builder
                    .eval(top_group.child(0).unwrap())
                    .param_push(loc)
                    .call_method("stdout", 1, loc)
                    ;
            }

            "format" if top_group.child_num()==0 => {
                let loc=top_group.tokens().start_loc();
                builder.result_string("", loc);

            }

            "format" => {
                use crate::clike1::compiler::format;
                let loc=top_group.tokens().start_loc();

                builder
                    .result_string("", loc)
                    ;

                //
                let mut j=0;
                //
                let Some(first_param)=top_group.child(0) else {return Ok(());};
                //

                //google says so (some of it atleast)
                if first_param.name2()==Some(MyGroup("string")) {
                    let TokenType::String(decoded,raw)=&first_param.tokens().first().unwrap().token_type else {
                        panic!("");
                    };

                    j+=1;
                    let str_loc = first_param.tokens().start_loc();
                    let mut raw_loc = str_loc;
                    raw_loc.calc("\"");
                    let items=format::parse(decoded,raw,raw_loc,)?;

                    for item in items {
                        match item {
                            format::FormatItem::Text(t) => {
                                builder
                                    .param_push(str_loc)
                                    .result_string(t, str_loc)
                                    .param_push(str_loc)
                                    .swap(str_loc)
                                    .call_method("add", 2, str_loc);

                            }
                            format::FormatItem::Placeholder(placeholder) => {
                                match placeholder {
                                    format::FormatPlaceholder::Positional(ploc) => {
                                        if let Some(x)=top_group.child(j) {
                                            builder
                                                .param_push(ploc)
                                                .eval(x)
                                                .param_push(ploc)
                                                .call_method("string", 1, ploc)
                                                .param_push(ploc)
                                                .swap(ploc)
                                                .call_method("add", 2, ploc);
                                            j+=1;
                                        }

                                    }
                                    format::FormatPlaceholder::Var { name, loc: vloc, chain } => {
                                        builder
                                            .param_push(vloc) //prev str
                                            .get_var_ext(name, chain.is_empty(), vloc)
                                            ;
                                        if chain.is_empty() {
                                            builder
                                                .block_start(None, vloc)
                                                    .block_start(None, vloc)
                                                        .to_block_end(JmpCond::Undefined, 0, vloc)
                                                        .param_push(vloc)
                                                        .call_method("string", 1, vloc)
                                                        .to_block_end(JmpCond::None, 1, vloc)
                                                    .block_end(vloc)
                                                    .result_string("undefined", vloc)
                                                .block_end(vloc);
                                        } else {
                                            for a in chain {
                                                match a {
                                                    format::FormatAccess::Field(field_type, floc) => {
                                                        builder.param_push(floc);

                                                        match field_type {
                                                            format::FieldType::Index(x) => {
                                                                builder.result_int(x);
                                                            }
                                                            format::FieldType::Name(x) => {
                                                                builder.result_string(x, floc);
                                                            }
                                                        }

                                                        builder
                                                            .param_push(floc)
                                                            .swap(floc)
                                                            .call_method("_field", 2, floc);
                                                    }
                                                    format::FormatAccess::Index(x, iloc) => {
                                                        builder
                                                            .param_push(iloc)
                                                            .result_int(x)
                                                            .param_push(iloc)
                                                            .swap(iloc)
                                                            .call_method("_index", 2, iloc);
                                                    }
                                                }
                                            }

                                            builder
                                                .param_push(vloc)
                                                .call_method("string", 1, vloc)
                                                ;

                                        }

                                        builder
                                            .param_push(vloc)
                                            .swap(vloc)
                                            .call_method("add", 2, vloc);
                                    }
                                }
                            }
                        }
                    }
                }

                //add remaining vals space separated
                for k in j .. top_group.child_num() {
                    let arg=top_group.child(k).unwrap();
                    let aloc=arg.tokens().start_loc();

                    //separating spaces
                    if k>0 {
                        builder
                            .param_push(aloc)
                            .result_string(" ", aloc)
                            .param_push(aloc)
                            .swap(aloc)
                            .call_method("add", 2, aloc)
                            ;
                    }

                    //val
                    builder
                        .param_push(aloc)
                        .eval(arg)
                        .param_push(aloc)
                        .call_method("string", 1, aloc)
                        .param_push(aloc)
                        .swap(aloc)
                        .call_method("add", 2, aloc)
                        ;
                }

            }
            "label" => {
                let name = top_group.child(0).unwrap().tokens();
                builder.label(name.identifier().unwrap(), name.start_loc());
            }
            "goto" => {
                let name = top_group.child(0).unwrap().tokens();
                builder.goto(JmpCond::None, name.identifier().unwrap(), name.start_loc());
            }
            _ => {
                panic!("{}",top_group_name.0);
            }
        }

        //
        Ok(())
    }
}

