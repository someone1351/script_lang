/*

todo:
* remove cede/take,
** replace takeables with prev parsed
** when taking prev, need to check if the group it is in needs to be removed or not if it is empty after having prev removed
*** how to tell if group needs to be removed?
**** it's tokens start/end are the same?
***** what if [Always, X.opt()].and()
****** can't be taken from, so doesn't matter
***** what if X.opt().group()
*** has to do with Or?
**** only grammars in Or are saved eg Or(And(X,Y),X) ? No want the X from the And
** still need take, might aswell keep cede for it to be used in certain circumstances
** when doing prev, what if or(and(X,Y,Z),and(X,Y)), should X,Y from the first be stored?

*/
// // #![allow(unused_variables)]
// #![allow(unused)]
// mod compiler_error;
// mod cmds;
pub mod rules;
pub mod error;
pub mod tokens;
pub mod format;

// mod builder_error;

// pub mod tokeniser;
pub mod tokeniser2;

use crate::builder::{Builder, BuilderError};
// use crate::clike::compiler::builder_error::BuilderErrorType;
use crate::clike1::compiler::rules::MyGroup;
// use crate::clike::compiler::tokeniser::tokenise;
use crate::clike1::compiler::tokeniser2::{tokenise2, MyKeyword, TokenType};
use crate::clike1::compiler::tokens::Tokens;
use crate::clike1::grammar::container::WalkGroupContainer;
// use crate::clike1::grammar::utils::groups_debug_print;
use crate::clike1::grammar::walker::GrammarWalker;
use crate::clike1::grammar::GrammarWalkError;
// use crate::clike::tokenizer::input::Input;
// use crate::ccexpr_compiler::grammar::grammar_run;
// use std::path::PathBuf;
// use super::parser::parse;
// use crate::clike::tokenizer::{tokenize, TokenIterContainer, TokenTypeContainer, TokenizerErrorType};
use crate::primitive_types::StringVal;

use crate::{build::*, compiler::builder};
// use super::ccexpr_tokenizer::*;

use core::panic;
use std::path::Path;

use crate::compiler::ast;


pub use error::*;

// use super::super::builder::*;

// use cmds::*;

// pub type CExprBuilder<'a>=Builder<'a,PrimitiveIterContainer<'a>,BuilderErrorType>;
// type CExprBuilderTaken<'a>=BuilderTaken<'a,PrimitiveIterContainer<'a>,BuilderErrorType>;

// pub type Cmd = for<'a> fn(&mut PrimitiveIterContainer<'a>, &mut CExprBuilder<'a>) -> Result<(),BuilderError<BuilderErrorType>>;




    // pub fn run<'a,'t,'g>(&self,
    //     // builder:&mut CExprBuilder<'a>,
    //     builder:&mut Builder<'a,WalkGroupContainer<'t,'g>,BuilderErrorType>,
    //     top_group:WalkGroupContainer<'t,'g>,
    //     next_anon_id:&mut usize,
    // ) -> Result<(),BuilderError<BuilderErrorType>> {

// type ClikeBuilder<'a,'t,'g> = Builder<'a,WalkGroupContainer<'g,MyGroup<'g>,Tokens<'t>>,BuilderErrorType>;
// type ClikeBuilderResult=Result<(), BuilderError<BuilderErrorType>>;

pub struct Compiler {
    // cmds : HashMap<&'static str,Vec<Cmd>>,

}

impl Compiler {

    pub fn new() -> Self {

        Self {
            // cmds
        }
    }







    pub fn compile<'p,'t,>(&self,src : &'t str, version:usize, path : Option<&'p Path>, keep_src : bool, ) -> Result<BuildT,CompileError<'p,'t>> {


        // let src= StringVal::new(src);
        // let pathbuf=path.map(|x|x.to_path_buf());


        // let tokens= tokenise(src,path)?;

        // let start_time = std::time::Instant::now();
        let tokens= tokenise2(src,path)?;
        let tokens=Tokens::new(&tokens);

        // let time_elapsed=start_time.elapsed().as_secs_f64();
        // println!("tokeniser2 Time elapsed: {time_elapsed:?} " ,);
        // println!("tokens1={tokens:?}");
        //

    // let start_time = std::time::Instant::now();



    //     let tokenized=tokenize(src, rules::is_keyword );
    // let time_elapsed=start_time.elapsed().as_secs_f64();

    // println!("tokenizer Time elapsed: {time_elapsed:?} " ,);
        // println!("tokens2={:?}",tokenized.as_ref().map(|x|x.tokens()));
        // return Ok(BuildT::new(Build::default()));
        //
        // let Ok(tokenized)=tokenized else {
        //     let e=tokenized.err().unwrap();

        //     match e.error_type {
        //         TokenizerErrorType::Unexpected => {
        //             panic!("TokenizerErrorType::Unexpected");
        //         }
        //         _ => {
        //             // return Err(ParserError { loc: e.loc, error_type: ParserErrorType::Tokenizer(e.error_type) });
        //             return Err(CompileError{path:pathbuf,src,loc:e.loc,error_type:CompileErrorType::Tokenizer(e.error_type)});
        //         }
        //     }
        // };

        // //
        let mut walker=GrammarWalker::new(tokens, rules::get_non_term,);
        // walker.set_debug(true);

        // let start_time = std::time::Instant::now();
        let result=walker.run(rules::MyNonTerm::Start);
        // let time_elapsed=start_time.elapsed().as_secs_f64();

        //
        if let Err(e)=result {


            // println!("Time elapsed: {time_elapsed:?} {}" ,walker.step_count());

            match e {
                GrammarWalkError::FailedParse => {
                    let expecteds=walker.expects_string();

                    let error_type= if expecteds.is_empty() {
                        CompileErrorType::ParserUnexpected
                    } else {
                        CompileErrorType::ParserExpected(expecteds)
                    };
                    // let error_type=CompileErrorType::ParserExpected(expecteds);

                    return Err(CompileError{path,src:Some(src),loc:
                        // walker.last_loc()
                        walker.remaining_tokens().start_loc()
                        ,error_type});

                    // return Err(CompileError{path:pathbuf,src,loc:walker.last_loc(),error_type:CompileErrorType::ParserExpected(walker.expects_string())});
                }
                // GrammarWalkError::Unfinished => todo!(),
                // GrammarWalkError::RecursiveNonTerm(_) => todo!(),
                // GrammarWalkError::MissingNonTerm(_) => todo!(),
                _ => {
                    // println!("{:?} {:?}",walker.expecteds_string(),walker.last_loc());
                    panic!("{e:?}");
                }
            }
        }

        // //
        // println!("-----------------");
        // // if true {

        // //     let walk2=walker.get_walk1(false);

        // //     let mut stk: Vec<(WalkGroupContainer<'_, MyGroup<'_>, TokenIterContainer<'_>>, usize)>=vec![(walk2.root(),0)];

        // //     while let Some((cur,depth))=stk.pop() {
        // //         let indent="    ".repeat(depth);
        // //         // let xx= cur.tokens().map(|x|format!("{x:?}")).collect::<Vec<_>>().join(", ");
        // //         // println!("{indent}group: {:?} : [{}]",cur.name2(),xx);
        // //         if let Some(name)=cur.name2() {
        // //             // let xx= cur.tokens().map(|x|format!("{x:?}")).collect::<Vec<_>>().join(", ");
        // //             println!("{indent}group: {name:?}",);
        // //             stk.extend(cur.children().rev().map(|c|(c,depth+1)));

        // //             if cur.child_num()==0 {
        // //                 for t in cur.tokens() {
        // //                     println!("{indent}    {t:?}");
        // //                 }
        // //             }
        // //         } else  {
        // //             for t in cur.tokens() {
        // //                 println!("{indent}{t:?}");
        // //             }

        // //         }
        // //     }

        // //     println!("1_____");
        // //     for (i,g) in walk2.groups.iter().enumerate() {
        // //         println!("{i}: {:?} : {:?} : {:?}",g.name,g.children,g.tokens);
        // //     }
        // // }

        let walk=walker.get_walk2();
        super::grammar::utils::groups_debug_print(walk.root(),false);

        // // //     println!("2_____");
        // // //     for (i,g) in walk.groups.iter().enumerate() {
        // // //         println!("{i}: {:?} : {:?} : {:?}",g.name,g.children,g.tokens);
        // // //     }
        // // // println!("===---===2a");
        // // // println!("{}",walk.root());
        // // println!("===---===2b");
        // groups_debug_print(walk.root(),true);


        // println!("===---===1");
        // {
        //     let walk=walker.get_walk1();
        //     groups_debug_print(walk.root(),false);

        // }
        // // {
        // //     enum Thing<'g,TS>
        // //     where
        // //         TS:Clone+TokenIterTrait,
        // //     {
        // //         Tokens(TS),
        // //         Group(WalkGroupContainer<'g,TS>),
        // //     }
        // //     let mut stk= vec![(Thing::Group(walk.root()),0)];

        // //     while let Some((cur,depth))=stk.pop() {
        // //         let indent="    ".repeat(depth);

        // //         // println!()

        // //         match cur {
        // //             Thing::Tokens(_) => {

        // //             }
        // //             Thing::Group(group) => {
        // //                 if !group.children().is_empty() {
        // //                     let betweens=group.between_tokens();

        // //                     // for i in 0..betweens.len
        // //                 }

        // //                 stk.extend(group.children().map(|g|(Thing::Group(g),depth+1)));

        // //             }
        // //         }

        // //     }
        // // }

        // println!("Time elapsed: {time_elapsed:?} {}" ,walker.step_count());

        // return Ok(BuildT::new(Build::default()));

        // let start_time = std::time::Instant::now();
        // //
        let mut builder = builder::Builder::new();
        // // // // // builder.eval(parsed.root_block_primitive().get_block().unwrap().primitives());
        for g in walk.root().children() {
            // println!("={:?}",g.name());

            builder.eval(g);
        }

        //
        // builder.end_stack_check();

        // // builder
        // //     .block_start(None)
        // //     .result_int(4)
        // //     .param_push()
        // //     .param_push()
        // //     .param_push()
        // //     .to_block_end(JmpCond::Nil, 0)
        // //     .param_push()
        // //     .block_end()
        // //     // .result_nil()
        // //     .param_push()
        // //     ;

        // //builder needs to be passed a primitive_iter instead of primitive?

        //
        let mut ast = ast::Ast::new(); //true
// .map_err(|e|{
//                 let ee=CompileError{
//                 src:Option(src),
//                 path,
//                 error_type: CompileErrorType::Builder(e.error_type),
//                 loc: e.loc,
//             };
//             e
//             })
        if let Err(e)=builder.generate_ast(&mut ast,|builder,group|{
            self.run(builder, group,)
        }) {
            return Err(CompileError{path,src:Some(src),loc:e.loc,error_type:CompileErrorType::Builder(e.error_type)});
        }

        // if let Err(e)=ast.calc_vars() { //false
        //     return Err(CompileError{path,src:Some(src),loc:e.loc,error_type:CompileErrorType::AstVar(e.error_type)});
        // }

        // if let Err(e)=ast.calc_labels_gotos() {
        //     return Err(CompileError{path,src:Some(src),loc:e.loc,error_type:CompileErrorType::AstVar(e.error_type)});
        // }

        // ast.mark_tail_calls();

        // // //
        // let time_elapsed=start_time.elapsed().as_secs_f64();
        // println!("Time elapsed2: {time_elapsed:?}" ,);
        // //
        // // if print_ast { ast.print(); }
        // // ast.print();

        // //
        let kept_src=if keep_src {Some(StringVal::new(src))} else {None};
        let build = match ast.compile(version, path, kept_src,true,true) {
            Ok(x) => x,
            Err(e) => {
                return Err(CompileError{path,src:Some(src),loc:e.loc,error_type:CompileErrorType::AstVar(e.error_type)});
            }
        };


        Ok(BuildT::new(build))

        // //
        // Ok(BuildT::new(Build::default()))
    }


    pub fn run<'a,'p,'t,'g>(&self,
        // builder:&mut CExprBuilder<'a>,
        // path : Option<&'p Path>,
        builder:&mut Builder<'a,WalkGroupContainer<'g,MyGroup<'g>,Tokens<'t>>,BuilderErrorType>,
        top_group:WalkGroupContainer<'g,MyGroup<'g>,Tokens<'t>>,
        // next_anon_id:&mut usize,
    ) -> Result<(),
        BuilderError<BuilderErrorType>
        // CompileError<'p,'t>
        > {
        // println!("{:?}:",top_group_name.0);

        // *next_anon_id+=1;
        // builder.set_anon_scope(*next_anon_id);

        let Some(top_group_name)=&top_group.name2() else {panic!("");};

        match top_group_name.0 {
            "primitive" => {
                if let Some(p)=top_group.tokens().first() {
                    builder.loc(p.start_loc);
                    //println!("\t{:?}",p.token_type());

                    match &p.token_type {
                        &TokenType::Float(x) => { builder.result_float(x); },
                        &TokenType::Int(x) => { builder.result_int(x); },
                        TokenType::String(x,_) => { builder.result_string(x); },
                        &TokenType::Identifier(x) => { builder.get_var(x); },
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

                builder.block_start(None);

                for c in top_group.children() {
                    builder
                        // .loc(c.tokens().start_loc()) //google
                        .eval(c)
                        .to_block_end(cond,0)
                        ;
                }

                builder.block_end();
            }
            "bit_and"|"bit_xor"|"bit_or" => {
                let func=top_group_name.0;
                let mut cs=top_group.children();

                builder.eval(cs.next().unwrap());

                while let Some((infix,c))=cs.next().map(|infix|(infix,cs.next().unwrap())) {
                    builder
                        .param_push()
                        .eval(c)
                        .param_push()
                        .swap()
                        .loc(infix.tokens().start_loc()) //google
                        .call_method(func, 2)
                        ;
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
                    .param_push()
                    .eval(lhs)
                    .param_push()
                    .loc(op.tokens().start_loc()) //google
                    .call_method(func,2)
                    ;
            }
            "factor"|"term" => {
                let mut cs=top_group.children();
                builder
                    .eval(cs.next().unwrap())
                    ;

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

                    builder
                        .param_push()
                        .eval(cs.next().unwrap())
                        .param_push()
                        .swap()
                        .loc(op.tokens().start_loc())
                        .call_method(func, 2)
                        ;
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
                    .param_push()
                    .loc(top_group.tokens().start_loc()) //google
                    .call_method(func, 1);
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
            // "call_path_field" => { //google says so
            //     let field = top_group.child(0).unwrap();
            //     let field_name = field.tokens().identifier().unwrap();
            //     let params = top_group.child(1).unwrap();

            //     builder
            //         .param_push() //self
            //         .eval(field)
            //         .param_push() //field
            //         .swap()
            //         .loc(top_group.tokens().start_loc())
            //         .call_method("_field", 2)

            //         .block_start(None)
            //             .decl_anon_var("callee") //field_val
            //             .eval(params) //call params
            //             .get_anon_var("callee")
            //             .loc(top_group.tokens().start_loc())
            //             .call_result(params.child_num(), Some(field_name))
            //         .block_end();
            // }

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

                // if top_group.child_num()==0 {
                //     return Ok(());
                // }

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
                builder
                    .loc(name.start_loc())
                    .label(name.identifier().unwrap());
            }
            "goto" => {
                let name = top_group.child(0).unwrap().tokens();
                builder
                    .loc(name.start_loc())
                    .goto(JmpCond::None, name.identifier().unwrap());
            }
            _ => {
                panic!("{}",top_group_name.0);
                // builder.eval(primitive)
                // top_group.children()

            }
        }

        //

        Ok(())
    }

}

