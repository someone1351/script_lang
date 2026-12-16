
// // #![allow(unused_variables)]
// #![allow(unused)]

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
use crate::compiler::ast;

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
        super::grammar::utils::groups_debug_print(walk.root(),false);

        // //
        let mut builder = builder::Builder::new();
        for g in walk.root().children() {
            builder.eval(g);
        }

        //
        let mut ast = ast::Ast::new(); //true

        if let Err(e)=builder.generate_ast(&mut ast,|builder,group|{
            self.run(builder, group,)
        }) {
            return Err(CompileError{path,src:Some(src),loc:e.loc,error_type:CompileErrorType::Builder(e.error_type)});
        }

        // //
        let kept_src=if keep_src {Some(StringVal::new(src))} else {None};
        let build = match ast.compile(version, path, kept_src,) {
            Ok(x) => x,
            Err(e) => {
                return Err(CompileError{path,src:Some(src),loc:e.loc,error_type:CompileErrorType::AstVar(e.error_type)});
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
                    // builder.loc(p.start_loc);
                    //println!("\t{:?}",p.token_type());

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

                    self.prev_loc=loc;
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
                        // .loc(c.tokens().start_loc()) //google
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
                    // let op=cs.next().unwrap();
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

            "neg"|"not"|"bit_not" => {
                let func=match top_group_name.0 {
                    "neg" => "neg",
                    "not" => "not",
                    "bit_not" => "bit_not",
                    _ => panic!(""),
                };

                builder
                    .param_push(self.prev_loc)
                    .call_method(func, 1, top_group.tokens().start_loc());
            }

            "prefixes" => {
                let prefixes=top_group.child(0).unwrap().children();
                let val=top_group.child(1).unwrap();

                builder.eval(val);

                for p in prefixes.rev() {
                    let func=match p.name2().unwrap().0 {
                        "not" => "not",
                        "neg" => "neg",
                        "bit_not" => "bit_not",
                        x => panic!("{x}"),
                    };

                    builder
                        .param_push()
                        .loc(p.tokens().start_loc())
                        .call_method(func, 1)
                        ;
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
                // let is_symbol = field_inner.name()=="field_name";
                let func = match field_inner.name2().unwrap().0 {
                    "field_name"|"field_index" => "_field",
                    "expr" => "_index",
                    _ => panic!(""),
                };

                builder
                    .param_push() //self
                    .eval(field_inner)
                    .param_push() //val
                    .swap() //todo remove
                    .loc(top_group.tokens().start_loc())
                    // .get_field(is_symbol)
                    .call_method(func, 2)
                    ;
            }
            "field_name" => {
                builder
                    .loc(top_group.tokens().start_loc()) //google
                    .result_string(top_group.tokens().identifier().unwrap());
            }
            "field_index" => {
                builder
                    .loc(top_group.tokens().start_loc()) //google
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
                    "xor" => "xor",
                    "eq" => "",
                    _ => {panic!("");}
                    };

                //
                builder
                    // .loc(val.tokens().start_loc())
                    .eval(val);

                //
                if !func.is_empty() {
                    builder
                        .param_push()
                        .loc(name.start_loc())
                        .get_var(name.identifier().unwrap())
                        .param_push()
                        .loc(op.tokens().start_loc())
                        .call_method(func, 2)
                        ;
                    // op.tokens().start_loc()
                }
                // else {
                //     val.tokens().start_loc()
                // };

                //
                builder
                    // .loc(set_loc)
                    .set_var(name.identifier().unwrap())
                    ;
            }

            "set_field"|"set_index" => {
                let postfixes = top_group.child(0).unwrap();
                let var=postfixes.child(0).unwrap();
                let field_index_calls=postfixes.child(1).unwrap();
                let op = top_group.child(1).unwrap();
                let to_expr = top_group.child(2).unwrap();
                let end_field_index = field_index_calls.child_num()-1;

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
                    let func = match field_inner.name2().unwrap().0 {
                        "field_name" | "field_index" => "_field",
                        "expr" => "_index",
                        _ => panic!(""),
                    };

                    builder
                        .param_push() // container (for writeback set)
                        .param_push() // container_dup (for get)

                        .eval(field_inner) //key
                        .param_push() // key (for writeback set)
                        .param_push() // key_dup (for get)

                        .loc(field.tokens().start_loc())
                        .rot_left()
                        .call_method(func, 2) //get, result = child_container
                        ;
                }

                //
                let end_field = field_index_calls.child(end_field_index).unwrap();
                let end_field_inner = end_field.child(0).unwrap();
                let end_field_func = match end_field_inner.name2().unwrap().0 {
                    "field_name" | "field_index" => "_field",
                    "expr" => "_index",
                    _ => panic!(""),
                };

                //
                builder.param_push(); // target_container for setter

                //
                let op_method=match op.name2().unwrap().0 {
                    "add" => "add", "sub" => "sub", "mul" => "mul", "div" => "div", "mod" => "mod",
                    "bit_and" => "bit_and", "bit_or" => "bit_or", "bit_xor" => "bit_xor",
                    "and" => "and", "or" => "or",
                    "eq" => "", _ => {panic!("");},
                };

                //
                if !op_method.is_empty() {
                    builder.param_push(); // target_container_dup (for get)
                }

                //get end
                builder
                    .eval(end_field_inner) //key
                    .param_push(); // key, for set

                //
                if !op_method.is_empty() {
                    builder
                        .param_push() // key (for get)
                        .rot_left()
                        .loc(end_field.tokens().start_loc())
                        .call_method(end_field_func, 2) //end_val
                        .param_push(); // push end_val
                }

                //to_val
                builder.eval(to_expr);

                //op method
                if !op_method.is_empty() {
                    builder
                        .param_push() // push to_val
                        .loc(op.tokens().start_loc())
                        .swap() //so in expected order
                        .call_method(op_method, 2) // result = new to val
                        ;
                }

                //
                builder
                    .param_push() //original or new to_val
                    .swap() // [.., container,key,to] => [.., container,to,key]
                    .rot_left() // [.., container,to,key] => [.., to,key,container]
                    .loc(end_field.tokens().start_loc())
                    .call_method(end_field_func, 3); // pops 3 params, result = setter return value (Void or updated container)



                //reverse writeback
                // 4. Write-back loop for intermediate containers
                let wb_end_label = builder.new_anon_id();

                for i in (wb_start..end_field_index).rev() {
                    let field = field_index_calls.child(i).unwrap();
                    let field_inner = field.child(0).unwrap();
                    let func = match field_inner.name2().unwrap().0 {
                        "field_name" | "field_index" => "_field",
                        "expr" => "_index",
                        _ => panic!(""),
                    };
                    builder
                        .anon_goto(JmpCond::Void, wb_end_label)
                        .param_push()
                        .swap()
                        .rot_left()
                        .loc(field.tokens().start_loc())
                        .call_method(func, 3);
                }

                //root var writeback
                if last_call_chain_ind.is_none() && var.name2().map(|g| g.0) == Some("primitive") {
                    if let Some(tok) = var.tokens().first() {
                        if let TokenType::Identifier(root_name) = tok.token_type {
                            builder
                                .anon_goto(JmpCond::Void, wb_end_label)
                                .loc(tok.start_loc)
                                .set_var_ext(root_name, true,true);
                        }
                    }
                }

                //
                builder.anon_label(wb_end_label);

            }
            "call_val" => {
                let params=top_group.child(0).unwrap();
                let self_var=builder.new_anon_id();

                builder
                    .block_start(None) //todo remove

                        .decl_anon_var(self_var, ) //todo remove
                        // .set_anon_var("self") //todo remove

                        //
                        .eval(params)

                        //
                        .get_anon_var(self_var) //todo remove, replace with push above it's decl?

                        //
                        .loc(top_group.tokens().start_loc())
                        .call_result(params.child_num(),None)

                    .block_end() //todo remove
                    ;
            }
            "call_field" => {
                let field= top_group.child(0).unwrap(); //file_name
                let field_name=field.tokens().identifier().unwrap();
                let params=top_group.child(1).unwrap();
                let self_var=builder.new_anon_id();

                builder
                    .block_start(None) //todo remove

                        .decl_anon_var(self_var) //todo remove
                        // .set_anon_var("self") //todo remove

                        //
                        // .block_start(None)
                        .block_start(None)
                            //
                            .eval(params)

                            //
                            .get_anon_var(self_var) //todo remove, replace with push above it's decl?
                            .param_push() //self

                            //
                            .loc(top_group.tokens().start_loc())
                            // .call_field(params.child_num(),)
                            .try_call_method(field_name, params.child_num()+1)


                            .to_block_end(JmpCond::NotUndefined, 0,)

                            // .dup() //self

                            .eval(field) //field_name
                            .param_push() //field
                            .swap()

                            .loc(top_group.tokens().start_loc())
                            .call_method("_field",2)

                            .call_result(params.child_num(), //+1,
                                Some(field_name),
                            )
                            // .to_block_end(JmpCond::None, 1)
                        .block_end()
                            // .pop_params(params.child_num()+1)
                        // .block_end()

                        // .call_method(name, params_num)
                    .block_end() //todo remove
                    ;
            }

            "call_func" => {
                let name= top_group.child(0).unwrap().tokens();
                let params= top_group.child(1).unwrap();

                builder
                    .eval(params)
                    .loc(name.start_loc())
                    .call(name.identifier().unwrap(), params.child_num());
            }
            "params" => {
                for p in top_group.children().rev() {
                    builder
                        .eval(p)
                        // .loc(p.tokens().start_loc())
                        .param_push();
                }
            }
            "block" => {
                builder.block_start(None);

                for x in top_group.children() {
                    builder.eval(x);
                }

                builder.block_end();
            }
            "if" => {
                //
                builder.block_start(None);

                //
                for c in top_group.children() {
                    if c.name2().unwrap().0=="cond" {
                        builder
                            .block_start(None)
                                .eval(c.child(0).unwrap())
                                .loc(c.tokens().start_loc()) //google
                                .to_block_end(JmpCond::False,0)
                                .eval(c.child(1).unwrap())
                                .to_block_end(JmpCond::None,1)
                            .block_end();
                    } else if c.name2().unwrap().0=="else" {
                        builder.eval(c.child(0).unwrap());
                    } else {
                        panic!("");
                    }
                }

                //
                builder.block_end();
            }

            //google
            "for" => {
                let var = top_group.child(0).unwrap().tokens().identifier().unwrap();
                let from = top_group.child(1).unwrap();
                let for_op = top_group.child(2).unwrap();
                let func = match for_op.name2().unwrap().0 {
                    "to" => "lt",
                    "to_eq" => "le",
                    _ => panic!(""),
                };
                let to = top_group.child(3).unwrap();
                let body = top_group.child(4).unwrap();
                let num_var = builder.new_anon_id();
                let ret_var = builder.new_anon_id();

                builder
                    .block_start(None)
                    .decl_var_start(var)
                    .eval(to)
                    .decl_anon_var(num_var)
                    .result_void()
                    .decl_anon_var(ret_var)
                    .eval(from)
                    .decl_var_end()
                    .block_start(Some("loop"))
                        .block_start(Some("continue")) // <-- Inner block for `continue`
                            .get_anon_var(num_var)
                            .param_push()
                            .get_var(var)
                            .param_push()
                            .loc(for_op.tokens().start_loc())
                            .call_method(func, 2)
                            .to_block_end(JmpCond::False, 1) // Exits "loop" when condition is false
                            .result_void()
                            .eval(body)
                            .set_anon_var(ret_var)
                        .block_end() // <-- `continue` jumps right here!
                        .result_int(1)
                        .param_push()
                        .get_var(var)
                        .param_push()
                        .loc(top_group.tokens().start_loc())
                        .call_method("add", 2)
                        .set_var(var)
                        .to_block_start(JmpCond::None, 0)
                    .block_end() // <-- `break` jumps right here!
                    .get_anon_var(ret_var)
                    .block_end()
                ;
            }

            //google
            "while" => {
                let cond = top_group.child(0).unwrap();
                let body = top_group.child(1).unwrap();
                let ret_var = builder.new_anon_id();

                builder
                    .loc(top_group.tokens().start_loc())
                    .block_start(None)
                    .result_void()
                    .decl_anon_var(ret_var)
                    .block_start(Some("loop"))
                        // `cond` is inside inner "loop", but OUTSIDE inner "continue"
                        .eval_with_flags(cond, [("in_loop_cond", 1)])
                        .param_push()
                        .call_method("not", 1)
                        .to_block_end(JmpCond::True, 0)
                        .block_start(Some("continue")) // <-- Only wraps `body`!
                            .result_void()
                            .eval(body)
                            .set_anon_var(ret_var)
                        .block_end()
                        .to_block_start(JmpCond::None, 0)
                    .block_end()
                    .get_anon_var(ret_var)
                    .block_end()
                ;
            }
            "continue" => {
                let e=BuilderError::new(top_group.tokens().start_loc(), BuilderErrorType::ContinueNotInLoop);
                // let skip=builder.get_flag("in_loop_cond").is_some();
                // let skip = if skip {1} else {0};
                builder
                    .loc(top_group.tokens().start_loc()) //google
                    .to_block_end_label(JmpCond::None,"continue",
                        0, // skip,
                        Some(e))
                    ;
            }
            "break" => {
                let e=BuilderError::new(top_group.tokens().start_loc(), BuilderErrorType::ContinueNotInLoop);
                let skip=builder.get_flag("in_loop_cond").is_some();
                let skip = if skip {1} else {0};
                builder
                    .loc(top_group.tokens().start_loc()) //google
                    .to_block_end_label(JmpCond::None,"loop",skip,Some(e));
            }
            "return" => {
                if top_group.child_num()==1 {
                    builder.eval(top_group.child(0).unwrap());
                } else {
                    builder.result_void();
                }

                let e = BuilderError::new(top_group.tokens().start_loc(), BuilderErrorType::ReturnNotInFunc);
                builder
                    .loc(top_group.tokens().start_loc()) //google
                    .to_block_end_label(JmpCond::None, "func",0,Some(e));
            }
            "include" => {
                let v = top_group.tokens(); //.first().unwrap().get_string().unwrap();
                builder
                    .loc(v.start_loc())
                    .include(v.string().unwrap(), );
            }
            "var" => {
                let name= top_group.child(0).unwrap().tokens();
                let val= top_group.child(1);
                let mut no_writeback = false; //google

                // let assign_loc=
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
                    // val.tokens().start_loc()
                } else {
                    builder.result_nil();
                    // name.start_loc()
                } //;

                builder
                    .loc(name.start_loc()) //google
                    // .decl_var_start(name.identifier().unwrap(),)
                    .decl_var_start_ext(name.identifier().unwrap(), no_writeback)
                    // .loc(assign_loc)
                    .decl_var_end()
                    ;

                    // if val.is_some() {
                    //     builder
                    //         .loc(val.unwrap().tokens().start_loc())
                    //         .set_var(name.identifier().unwrap());
                    // }
            }

            "func" => {
                let name= top_group.child(0).unwrap().tokens();
                let name=name.identifier().unwrap();

                //
                let params= top_group.child(1).unwrap().children()
                    .map(|x|x.tokens().identifier().unwrap());

                let variadic = top_group.child(2).map(|x|x.name2().unwrap().0=="variadic").unwrap_or_default();
                let body= top_group.child(3).unwrap();

                //
                builder
                    .loc(top_group.tokens().start_loc()) //google
                    .func_start(params,variadic,Some(name))
                        .block_start(Some("func"))
                            .eval(body)
                            // .result_void()
                        .block_end()
                    .func_end()
                .decl_var_start(name,)
                .decl_var_end()
                ;

            }
            "lambda" => {

                let params= top_group.child(0).unwrap().children()
                    .map(|x|x.tokens().identifier().unwrap());
                let variadic = top_group.child(1).map(|x|x.name2().unwrap().0=="variadic").unwrap_or_default();
                let body= top_group.child(2).unwrap();

                //
                builder
                    .loc(top_group.tokens().start_loc()) //google
                    .func_start(params,variadic, None)
                        .block_start(Some("func"))
                            .eval(body)
                        .block_end()
                    .func_end();
            }

            "array" => {
                let elements= top_group.children();
                let d_var=builder.new_anon_id();

                builder
                    .loc(top_group.tokens().start_loc()) //google
                    .block_start(None)
                    .call_method("array", 0)
                    .decl_anon_var(d_var )
                    ;

                for e in elements {
                    builder
                        .eval(e)
                        .param_push()
                        .get_anon_var(d_var)
                        .param_push()
                        .loc(e.tokens().start_loc()) //google
                        .call_method("push", 2)
                        ;
                }

                builder
                    .get_anon_var(d_var)
                    .block_end()
                    ;
            }

            "dict" => {
                let elements= top_group.children();
                let d_var=builder.new_anon_id();

                builder
                    .loc(top_group.tokens().start_loc()) //google
                    .block_start(None)
                    .call_method("dict", 0)
                    .decl_anon_var(d_var, )
                    // .set_anon_var("d")
                    ;

                for e in elements {
                    let k=e.child(0).unwrap();
                    let v=e.child(1).unwrap();


                    builder
                        .eval(v)
                        .param_push();

                    if k.name2().unwrap().0=="name" {
                        builder
                            .loc(k.tokens().start_loc()) //google
                            .result_string(k.tokens().identifier().unwrap());
                    } else {
                        builder.eval(k);
                    }

                    builder
                        .param_push()
                        .get_anon_var(d_var)
                        .param_push()
                        .loc(e.tokens().start_loc()) //google
                        .call_method("insert", 3)
                        ;
                }

                builder
                    .get_anon_var(d_var)
                    .block_end()
                    ;
            }


            "println" => {
                builder
                    .eval(top_group.child(0).unwrap())
                    .param_push()
                    .loc(top_group.tokens().start_loc()) //google
                    .call_method("stdout", 1)

                    .result_string("\n")
                    .param_push()
                    .call_method("stdout", 1)
                    ;

            }

            "print" => {
                builder
                    .eval(top_group.child(0).unwrap())
                    .param_push()
                    .loc(top_group.tokens().start_loc()) //google
                    .call_method("stdout", 1)
                    ;
            }

            "format" if top_group.child_num()==0 => {
                builder.result_string("");

            }

            "format" => {
                use crate::clike1::compiler::format;

                //


                //
                builder
                    .loc(top_group.tokens().start_loc()) //google
                    .result_string("")
                    // .param_push()
                    ;

                //
                let mut j=0;
                //
                let Some(first_param)=top_group.child(0) else {return Ok(());};
                //

                //google says so (some of it atleast)
                // if let TokenType::String(decoded,raw)=&first_param.tokens().first().unwrap().token_type {
                if first_param.name2()==Some(MyGroup("string")) {
                    let TokenType::String(decoded,raw)=&first_param.tokens().first().unwrap().token_type else {
                        panic!("");
                    };

                    j+=1;
                    let mut raw_loc = first_param.tokens().start_loc();
                    raw_loc.calc("\"");
                    let items=format::parse(decoded,raw,raw_loc,)?;

                    for item in items {
                        match item {
                            format::FormatItem::Text(t) => {
                                builder
                                    .param_push()
                                    .loc(first_param.tokens().start_loc()) //google
                                    .result_string(t)
                                    .param_push()
                                    .swap()
                                    .call_method("add", 2);

                            }
                            format::FormatItem::Placeholder(placeholder) => {
                                match placeholder {
                                    format::FormatPlaceholder::Positional(loc) => {
                                        if let Some(x)=top_group.child(j) {
                                            builder
                                                .param_push()
                                                .eval(x)
                                                .loc(loc)
                                                .param_push()
                                                .call_method("string", 1)
                                                .param_push()
                                                .swap()
                                                .call_method("add", 2);
                                            j+=1;
                                        }

                                    }
                                    format::FormatPlaceholder::Var { name, loc, chain } => {
                                        builder
                                            .param_push() //prev str
                                            .loc(loc)
                                            .get_var_ext(name,chain.is_empty())
                                            ;
                                        if chain.is_empty() {
                                            builder
                                                .block_start(None)
                                                    .block_start(None)
                                                        .to_block_end(JmpCond::Undefined, 0)
                                                        .param_push()
                                                        .loc(loc) //google
                                                        .call_method("string", 1)
                                                        .to_block_end(JmpCond::None, 1)
                                                    .block_end()
                                                    .result_string("undefined")
                                                .block_end();
                                        } else {
                                            for a in chain {
                                                builder.param_push();

                                                match a {
                                                    format::FormatAccess::Field(field_type, loc) => {
                                                        builder.loc(loc);

                                                        match field_type {
                                                            format::FieldType::Index(x) => {
                                                                builder.result_int(x);
                                                            }
                                                            format::FieldType::Name(x) => {
                                                                builder.result_string(x);
                                                            }
                                                        }

                                                        builder
                                                            .param_push()
                                                            .swap()
                                                            .call_method("_field", 2);
                                                    }
                                                    format::FormatAccess::Index(x, loc) => {
                                                        builder
                                                            .loc(loc)
                                                            .result_int(x)
                                                            .param_push()
                                                            .swap()
                                                            .call_method("_index", 2);
                                                    }
                                                }
                                            }


                                        builder
                                            .param_push()
                                            .call_method("string", 1)
                                            ;

                                        }

                                        builder
                                            // .param_push()
                                            // .call_method("string", 1)

                                            .param_push()
                                            .swap()
                                            .call_method("add", 2);
                                    }
                                }
                            }
                        }
                    }
                }

                //add remaining vals space separated

                //
                // if j+1 != top_group.child_num() {
                //     builder.param_push();
                // }

                //
                for k in j .. top_group.child_num() {
                    let arg=top_group.child(k).unwrap();

                    //separating spaces
                    if k>0 {
                        builder
                            .param_push()
                            .loc(arg.tokens().start_loc()) //google
                            .result_string(" ")
                            .param_push()
                            .swap()
                            .call_method("add", 2)
                            ;
                    }

                    //val

                    builder
                        .param_push()

                        // .eval(top_group.child(k).unwrap())
                        .eval(arg)
                        // .loc(arg.tokens().start_loc()) //google

                        .param_push()
                        .call_method("string", 1)

                        .param_push()
                        .swap()
                        .call_method("add", 2)
                        ;

                    // if k+1!=top_group.child_num() {
                    //     builder.param_push();
                    // }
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

