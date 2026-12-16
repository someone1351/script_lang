// pub mod builder;

// pub mod error;
// mod node;


use std::collections::HashMap;
// use std::fmt::Debug;
// use std::marker::PhantomData;



// use std::collections::HashSet;
// use std::collections::HashMap;
// use std::fmt::Write;
// use std::path::Path;


// use error::AstError;

use crate::ast::error::AstError;

// use super::super::common::{*,instruction::JmpCond};
use super::super::build::*;
// use super::parser::*;
use super::super::ast::*;
// use error::*;
// use cmd_scope::*;
// use node::*;


// pub type Cmd = for<'a> fn(SExprContainer<'a>, &mut Builder<'a>) -> Result<(),BuilderError>;




//todo: allow return of both builderrs and asterrs, so that mistakes in cmds don't panic/crash the program
/*
todo
* instead of setting param loc, set optional loc for results, which the param loc is then gotten by
* * for params, if eval a code block, need to reset loc to the start of that block? no? eg b.loc(x).eval(y).push_param() the loc x will be used by push_param?
* is start/end loc really needed for params? would be simpler just to have the start loc

* make builder methods request file/line so on error can see where it came from
* should setfields be required to return the object they modified? which then can be used for the next set_field in the chain
** does that make sense? shouldn't it return the value it was set to?

* instead of try method, could just return undefined on missing methods?
*/
use std::fmt::Debug;

#[derive(Debug,Clone)]
pub enum BuilderErrorTypeWrapper<E>
where
    E:Clone+Debug,

{
    Builder(E),
    Ast(AstError),
}


#[derive(Clone,Debug)]
pub struct BuilderError<E>
where
    E:Clone+Debug,
{
    // pub path:Option<PathBuf>,
    pub loc : Loc,
    pub error_type : BuilderErrorTypeWrapper<E>,
}

impl<E> BuilderError<E>
where
    E:Clone+Debug,
{
    pub fn new(loc : Loc, error_type : E) -> Self {
        Self{loc,error_type:BuilderErrorTypeWrapper::Builder(error_type)}
    }

    pub fn from_ast(loc: Loc, error_type: AstError) -> Self {
        Self { loc, error_type: BuilderErrorTypeWrapper::Ast(error_type), }
    }
}


// #[derive(Debug,Clone)]
pub enum BuilderNodeType<'a,T,E>
where
    T:Clone+'a,
    E:Clone+Debug,


{
    // SetLoc(Loc),
    EvalPrimitive{
        primitive:T,
        data:HashMap<&'a str,usize>,
    },
    EvalFunc{
        func:Box<dyn Fn(&mut Builder<'a,T,E>)->Result<(),BuilderError<E>>+'a>,
        data:HashMap<&'a str,usize>,
    },

    Ast(Box<dyn Fn(&mut Ast<'a>)->Result<(),BuilderError<E>>+'a>),

}


// // #[derive(Debug)]
// pub struct BuilderNode<'a,T,E>
// where
//     T:Clone+'a,
//     E:Clone+Debug,
// {
//     pub node_type:BuilderNodeType<'a,T,E>,
//     pub loc : Option<Loc>,
// }

// pub struct BuilderChunk {
//     start:usize,
//     cur_loc:Loc,
//     anon_id:usize,
// }

// pub struct BuilderTaken<'a,T,E>(Vec<BuilderNode<'a,T,E>>)
// where
//    T:Clone+'a,
//     E:Clone+Debug,
// ;

pub struct Builder<'a,T,E>
where
    T:Clone+'a,
    E:Clone+Debug,

{
    anon_gen:AnonIdGen,
    temp_stk : Vec<BuilderNodeType<'a,T,E>>,
    // cur_loc:Loc,
    // cur_anon_id:usize,

    // nodes : Vec<(Box<dyn Fn(&mut Ast<'a>)->Result<(),BuilderError<E>>+'a>,Loc)>,

    // temp_anon_id:usize,
    // temp_last_loc:Loc,
    // temp_stk_last_len : Option<usize>,

    cur_flags:HashMap<&'a str,usize>,
}

impl<'a,T,E> Builder<'a,T,E>
where
    T:Clone+'a,
    E:Clone+'a+Debug,
{

    pub fn get_flag(&self,n:&str) -> Option<usize> {
        self.cur_flags.get(n).cloned()
    }


    // //allows backtracking on inputs
    // pub fn mark(&mut self) {
    //     self.temp_last_loc=self.cur_loc; //also not needed?
    //     self.temp_anon_id=self.cur_anon_id; //not really needed?
    //     self.temp_stk_last_len = Some(self.temp_stk.len());
    //     // self.cur_anon_id+=1;
    // }
    // pub fn remove_mark(&mut self) {
    //     self.temp_stk_last_len=None;
    // }
    // pub fn discard_from_mark(&mut self) {
    //     if let Some(temp_stk_last_len)=self.temp_stk_last_len {
    //         self.cur_loc=self.temp_last_loc; //also not needed?
    //         self.cur_anon_id=self.temp_anon_id; //not really needed?
    //         self.temp_stk.truncate(temp_stk_last_len);
    //         // self.temp_stk_last_len=None;
    //     }
    // }

    // pub fn take_from_mark(&mut self) -> BuilderTaken<'a,T,E> {
    //     if let Some(temp_stk_last_len)=self.temp_stk_last_len {
    //         self.temp_stk_last_len=None;
    //         BuilderTaken(self.temp_stk.drain(temp_stk_last_len ..).collect())
    //     } else {
    //         BuilderTaken(Vec::new())
    //     }
    // }

    // pub fn extend(&mut self,taken:BuilderTaken<'a,T,E>) {
    //     self.temp_stk.extend(taken.0);
    // }

    //
    pub fn new() -> Self {
        Self {
            anon_gen:AnonIdGen::new(),
            temp_stk : Default::default(),
            // nodes : Default::default(),
            // cur_loc:Loc::zero(),
            // cur_anon_id:0,

            // temp_anon_id:0,
            // temp_last_loc:Loc::zero(),
            // temp_stk_last_len : None,

            cur_flags:Default::default(),
        }
    }
    // pub fn set_anon_scope(&mut self,anon_scope:usize) {
    //     self.cur_anon_id=anon_scope;
    // }
    // pub fn get_anon_scope(&self) -> usize {
    //     self.cur_anon_id
    // }
    pub fn new_anon_id(&mut self) -> AnonId {
        self.anon_gen.next_id()
    }
    // pub fn get_loc(& self) ->Loc {
    //     self.cur_loc
    // }
    // pub fn loc(&mut self, loc:Loc) -> &mut Self {
    //     self.temp_stk.push(BuilderNodeType::SetLoc(loc));
    //     self
    // }

    // pub fn no_loc(&mut self) -> &mut Self {
    //     self.cur_loc=None;
    //     self
    // }


    fn add_node<F>(&mut self,func:F) -> &mut Self
    where
        F:Fn(&mut Ast<'a>)->Result<(),BuilderError<E>>+'a,
    {
        self.temp_stk.push(BuilderNodeType::Ast(Box::new(func)));
        self
    }

    pub fn result_void(&mut self) -> &mut Self {
        // self.add_node(BuilderNodeType::ResultVoid)

        self.add_node(|ast|{
            ast.result_void();
            Ok(())
        })
    }

    pub fn result_nil(&mut self) -> &mut Self {
        // self.add_node(BuilderNodeType::ResultNil)

        self.add_node(|ast|{
            ast.result_nil();
            Ok(())
        })
    }

    pub fn result_bool(&mut self,x:bool) -> &mut Self {
        // self.add_node(BuilderNodeType::ResultBool(x))

        self.add_node(move|ast|{
            ast.result_bool(x);
            Ok(())
        })
    }

    pub fn result_int
        // <Q:Into<IntVal>>
        (&mut self,x:
            // Q,
            i64,
        ) -> &mut Self {
        // self.add_node(BuilderNodeType::ResultInt(x))
        // let x=x.into();

        self.add_node(move|ast|{
            ast.result_int(x);
            Ok(())
        })
    }

    pub fn result_float
        // <Q:Into<FloatVal>>
        (&mut self,x:
            // Q,
            f64,
        ) -> &mut Self {
        // self.add_node(BuilderNodeType::ResultFloat(x))
        let x=x.into();

        self.add_node(move|ast|{
            ast.result_float(x);
            Ok(())
        })
    }


    pub fn result_string(&mut self,x:&'a str,loc:Loc) -> &mut Self {
        // self.add_node(BuilderNodeType::ResultString(x))
        self.add_node(move|ast|{
            ast.result_string(x,loc);
            Ok(())
        })
    }

    pub fn param_push(&mut self,loc:Loc) -> &mut Self {
        // self.add_node(BuilderNodeType::StackParamPush)
        self.add_node(move|ast|{
            ast.stack_param_push(loc);
            Ok(())
        })
    }

    pub fn swap(&mut self,loc:Loc) -> &mut Self {
        // self.param_loc_swap();
        // self.add_node(BuilderNodeType::StackSwap)

        self.add_node(move|ast|{
            ast.stack_swap(loc);
            Ok(())
        })
    }

    pub fn rot_right(&mut self,loc:Loc) -> &mut Self {
        // self.param_loc_rot();
        // self.add_node(BuilderNodeType::StackRot)

        self.add_node(move|ast|{
            ast.stack_rot_right(loc);
            Ok(())
        })
    }

    pub fn rot_left(&mut self,loc:Loc) -> &mut Self {
        self.add_node(move|ast|{
            ast.stack_rot_left(loc);
            Ok(())
        })
    }
    pub fn dup(&mut self,loc:Loc) -> &mut Self {
        // self.param_loc_dup();
        // self.add_node(BuilderNodeType::StackDup)

        self.add_node(move|ast|{
            ast.stack_dup(loc);
            Ok(())
        })
    }

    // // not necessary? (can renable if needed)
    // pub fn pop(&mut self) -> &mut Self {
    //     // self.param_loc_rot();
    //     // self.add_node(BuilderNodeType::StackPop)



    //     self.add_node(move|ast|{
    //         ast.stack_pop(1)
    //             .map_err(|e|BuilderError::from_ast(loc, e))
    //         // .unwrap();
    //         // Ok(())
    //     })
    // }

    //
    // pub fn decl_global_var(&mut self,n:&'a str, init:bool) -> &mut Self {
    //     self.add_node(BuilderNodeType::DeclGlobalVar(n,init))
    // }
    pub fn decl_var(&mut self, name: &'a str,loc:Loc) -> &mut Self {


        self.add_node(move |ast| {
            ast.decl_var_start(name, ); //false,
            ast.decl_var_end(loc).map_err(|e| BuilderError::from_ast(loc, e))
            // ast.set_var(name, None).map_err(|e| BuilderError::from_ast(loc, e))
        })
    }

    pub fn decl_var_start(&mut self,name:&'a str,) -> &mut Self { //init_nil:bool
        // self.add_node(BuilderNodeType::DeclVarStart{name:n,init_nil,anon_id:None,})

        self.add_node(move|ast|{
            ast.decl_var_start(name,); //init_nil,
            Ok(())
        })
    }

    //google
    pub fn decl_var_start_ext(&mut self, name: &'a str, no_writeback: bool) -> &mut Self {
        self.add_node(move |ast| {
            ast.decl_var_start_ext(name, no_writeback);
            Ok(())
        })
    }
    pub fn decl_var_end(&mut self,loc:Loc) -> &mut Self {
        // self.add_node(BuilderNodeType::DeclVarEnd)


        self.add_node(move|ast|{
            ast.decl_var_end(loc).map_err(|e|BuilderError::from_ast(loc, e))
            // .unwrap();
            // Ok(())
        })
    }

    pub fn set_var(&mut self,name:&'a str,loc:Loc) -> &mut Self {
        self.set_var_ext(name, false,false,loc)
    }

    pub fn set_var_ext(&mut self,name:&'a str,allow_const:bool,is_writeback:bool,loc:Loc) -> &mut Self {
        // self.add_node(BuilderNodeType::SetVar{name:n,anon_id:None,})


        self.add_node(move|ast|{
            ast.set_var_ext(name,allow_const,is_writeback,loc);
                // .map_err(|e|BuilderError::from_ast(loc, e))
            // .unwrap();
            Ok(())
        })
    }
    pub fn get_var(&mut self,name:&'a str,loc:Loc) -> &mut Self {
        self.get_var_ext(name, false,loc)
    }

    pub fn get_var_ext(&mut self,name:&'a str,allow_undefined:bool,loc:Loc,) -> &mut Self {
        // self.add_node(BuilderNodeType::GetVar{name:n,anon_id:None,})


        self.add_node(move|ast|{
            ast.get_var(name,allow_undefined,loc);
                // .map_err(|e|BuilderError::from_ast(loc, e))
            // .unwrap();
            Ok(())
        })
    }
    pub fn decl_anon_var(&mut self,id:AnonId,loc:Loc) -> &mut Self {
        self.add_node(move|ast|{
            ast.decl_anon_var(id,loc);
            Ok(())
        })
    }

    pub fn decl_anon_named_var(&mut self,id:AnonId,name:&'a str,loc:Loc,) -> &mut Self {
        self.add_node(move|ast|{
            ast.decl_anon_named_var(id,name,loc);
            Ok(())
        })
    }

    pub fn set_anon_var(&mut self,id:AnonId,loc:Loc) -> &mut Self {
        self.add_node(move|ast|{
            ast.set_anon_var(id,loc);
            Ok(())
        })
    }
    pub fn set_anon_named_var(&mut self,id:AnonId,name:&'a str,loc:Loc) -> &mut Self {
        self.add_node(move|ast|{
            ast.set_anon_named_var(id,name,loc);
            Ok(())
        })
    }

    pub fn get_anon_var(&mut self,id:AnonId,loc:Loc,) -> &mut Self {
        self.add_node(move|ast|{
            ast.get_anon_var(id,loc);
            Ok(())
        })
    }


    pub fn get_anon_named_var(&mut self,id:AnonId,name:&'a str,loc:Loc) -> &mut Self {
        self.add_node(move|ast|{
            ast.get_anon_named_var(id,name,loc);
            Ok(())
        })
    }
    // pub fn get_anon_var_ext(&mut self,name:&'a str,allow_undefined:bool) -> &mut Self {
    //     // let anon_id=if self.in_cmd{Some(self.next_cmd_anon_id)}else{Some(0)};
    //     // let anon_id=Some(self.cur_anon_id);
    //     // self.add_node(BuilderNodeType::GetVar{name:n,anon_id,})


    //     self.add_node(move|ast|{
    //         ast.get_anon_var(name,anon_id,allow_undefined)
    //             .map_err(|e|BuilderError::from_ast(loc, e))
    //         // .unwrap();
    //         // Ok(())
    //     })
    // }
    pub fn call_anon_var(&mut self,id:AnonId,params_num:usize,loc:Loc) -> &mut Self {
        self.add_node(move|ast|{
            ast.get_anon_var(id,loc);
            ast.call_result(params_num, None,loc).map_err(|e|BuilderError::from_ast(loc, e))?;
            Ok(())
        })
    }

    pub fn call_anon_named_var(&mut self,id:AnonId,name:&'a str,params_num:usize,loc:Loc) -> &mut Self {
        self.add_node(move|ast|{
            ast.get_anon_named_var(id,name,loc);
            ast.call_result(params_num, None,loc).map_err(|e|BuilderError::from_ast(loc, e))?;
            Ok(())
        })
    }
    // pub fn set_field(&mut self,is_field_symbol:bool,is_last: bool) -> &mut Self {
    //     self.add_node(move|ast|{
    //         // ast.call_method("set_field", 3).unwrap();
    //         ast.set_field(is_field_symbol,is_last).unwrap();
    //         Ok(())
    //     })
    // }

    // pub fn get_field(&mut self,is_field_symbol:bool) -> &mut Self {
    //     self.add_node(move|ast|{
    //         // ast.call_method("get_field", 2).unwrap();
    //         ast.get_field(is_field_symbol).unwrap();
    //         Ok(())
    //     })
    // }

    // pub fn call_field(&mut self,params_num:usize,) -> &mut Self {
    //     self.add_node(move|ast|{
    //         ast.call_field( params_num, ).unwrap();
    //         Ok(())
    //     })
    // }

    pub fn call_method(&mut self,name:&'a str,params_num:usize,loc:Loc) -> &mut Self {
        // self.commit_param_locs();
        // self.add_node(BuilderNodeType::CallMethod(n,params_num))


        self.add_node(move|ast|{
            ast.call_method(name, params_num,loc).map_err(|e|BuilderError::from_ast(loc, e))
                // .unwrap();
            // Ok(())
        })
    }

    pub fn try_call_method(&mut self,name:&'a str,params_num:usize,loc:Loc) -> &mut Self {
        // self.commit_param_locs();
        // self.add_node(BuilderNodeType::CallMethod(n,params_num))


        self.add_node(move|ast|{
            ast.try_call_method(name, params_num,loc).map_err(|e|BuilderError::from_ast(loc, e))
            // .unwrap();
            // Ok(())
        })
    }

    // pub fn call_method_or_result(&mut self,name:&'a str,params_num:usize) -> &mut Self {
    //     // self.commit_param_locs();
    //     // self.add_node(BuilderNodeType::TryCallMethod(n,params_num))


    //     self.add_node(move|ast|{
    //         ast.call_method_or_result(name, params_num).unwrap();
    //         Ok(())
    //     })
    // }

    pub fn call(&mut self,name:&'a str,params_num:usize,loc:Loc) -> &mut Self {
        // self.commit_param_locs();
        // self.add_node(BuilderNodeType::Call{name:n,params_num,anon_id:None})


        self.add_node(move|ast|{
            ast.call_var_or_method(name, params_num, loc).map_err(|e|BuilderError::from_ast(loc, e))
            // .unwrap();
            // Ok(())
        })
    }

    pub fn call_result(&mut self,params_num:usize,call_name:Option<&'a str>,loc:Loc) -> &mut Self {
        // self.commit_param_locs();
        // self.add_node(BuilderNodeType::CallResult(params_num))


        self.add_node(move|ast|{
            ast.call_result(params_num,call_name,loc).map_err(|e|BuilderError::from_ast(loc, e))
            // .unwrap();
            // Ok(())
        })
    }

    pub fn get_var_or_call_method(&mut self,name:&'a str,loc:Loc) -> &mut Self {
        // self.commit_param_locs();
        // self.add_node(BuilderNodeType::CallMethodOrGetVar{name},)


        self.add_node(move|ast|{
            ast.get_var_or_call_method(name,loc).map_err(|e|BuilderError::from_ast(loc, e))
            // .unwrap();
            // Ok(())
        })
    }


    pub fn label(&mut self,label:&'a str,loc:Loc) -> &mut Self {
        self.add_node(move|ast|{
            ast.label(label,loc);
            Ok(())
        })
    }
    pub fn anon_label(&mut self,id:AnonId,loc:Loc) -> &mut Self {
        self.add_node(move|ast|{
            ast.anon_label(id,loc);
            Ok(())
        })
    }
    pub fn anon_named_label(&mut self,id:AnonId,name: &'a str,loc:Loc) -> &mut Self {
        self.add_node(move|ast|{
            ast.anon_named_label(id,name,loc);
            Ok(())
        })
    }
    pub fn goto(&mut self,cond:JmpCond,label:&'a str,loc:Loc) -> &mut Self {
        self.add_node(move|ast|{
            ast.goto(cond, label,loc);
            Ok(())
        })
    }
    pub fn anon_goto(&mut self,cond:JmpCond,id:AnonId,loc:Loc) -> &mut Self {
        self.add_node(move|ast|{
            ast.anon_goto(cond, id,loc);
            Ok(())
        })
    }
    pub fn anon_named_goto(&mut self,cond:JmpCond,id:AnonId,name:&'a str,loc:Loc) -> &mut Self {
        self.add_node(move|ast|{
            ast.anon_named_goto(cond, id,name,loc);
            Ok(())
        })
    }

    pub fn to_block_start(&mut self,cond:JmpCond,block_offset:usize,loc:Loc) -> &mut Self {
        // self.add_node(BuilderNodeType::BlockToStart(cond,block_offset))


        self.add_node(move|ast|{
            ast.to_block_start(cond, block_offset,loc).map_err(|e|BuilderError::from_ast(loc, e))
            // .unwrap();
            // Ok(())
        })
    }

    pub fn to_block_end(&mut self,cond:JmpCond,block_offset:usize,loc:Loc) -> &mut Self {
        // self.add_node(BuilderNodeType::BlockToEnd(cond,block_offset))


        self.add_node(move|ast|{
            ast.to_block_end(cond, block_offset,loc).map_err(|e|BuilderError::from_ast(loc, e))
            // .unwrap();
            // Ok(())
        })
    }

    // pub fn to_block_start_ext(&mut self,cond:JmpCond,block_offset:usize, pop_params:bool) -> &mut Self {
    //     // self.add_node(BuilderNodeType::BlockToStart(cond,block_offset))

    //     self.add_node(move|ast|{
    //         if pop_params {ast.pop_all_params();}
    //         ast.to_block_start(cond, block_offset).unwrap();
    //         Ok(())
    //     })
    // }
    // pub fn to_block_end_ext(&mut self,cond:JmpCond,block_offset:usize, pop_params:bool) -> &mut Self {
    //     // self.add_node(BuilderNodeType::BlockToEnd(cond,block_offset))

    //     self.add_node(move|ast|{
    //         if pop_params {ast.pop_all_params();}
    //         ast.to_block_end(cond, block_offset).unwrap();
    //         Ok(())
    //     })
    // }

    pub fn to_block_start_label(&mut self,cond:JmpCond,label:&'a str, skip:usize, err : Option<BuilderError<E>>,loc:Loc) -> &mut Self {
        // self.add_node(BuilderNodeType::BlockToStartLabel(cond,label,err))



        self.add_node(move|ast|{
            match ast.to_label_block_start(cond, label,skip,loc) {
                Ok(x) => {
                    if !x {
                        if let Some(err)=err.clone() {
                            return Err(err);
                        }
                    }
                    Ok(())
                }
                Err(e) => {
                    Err(BuilderError::from_ast(loc, e))
                }
            }
            // .unwrap();

            // Ok(())
        })
    }

    pub fn to_block_end_label(&mut self,cond:JmpCond,label:&'a str, skip:usize, err : Option<BuilderError<E>>,loc:Loc) -> &mut Self {
        // self.add_node(BuilderNodeType::BlockToEndLabel(cond,label,err))



        self.add_node(move|ast|{
            match ast.to_label_block_end(cond, label,skip,loc) {
                Ok(x) => {
                    if !x {
                        if let Some(err)=err.clone() {
                            return Err(err);
                        }
                    }

                    Ok(())
                }
                Err(e) => {
                    Err(BuilderError::from_ast(loc, e))
                }
            }
            // .unwrap();

            // Ok(())
        })
    }

    // pub fn block_start_label(&mut self,label:&'a str) -> &mut Self {
    //     self.add_node(BuilderNodeType::BlockStart(Some(label)))
    // }

    pub fn block_start(&mut self,label:Option<&'a str>,loc:Loc) -> &mut Self {
        // self.add_node(BuilderNodeType::BlockStart(label))

        self.add_node(move|ast|{
            ast.block_start(label,loc);
            Ok(())
        })
    }

    pub fn block_end(&mut self,loc:Loc) -> &mut Self {
        // self.add_node(BuilderNodeType::BlockEnd)



        self.add_node(move|ast|{
            ast.block_end().map_err(|e|BuilderError::from_ast(loc, e))
            // .unwrap();
            // Ok(())
        })
    }

    // pub fn end_stack_check(&mut self) -> &mut Self {


    //     self.add_node(move|ast|{
    //         ast.check_stack_params_zero()
    //             .map_err(|e|BuilderError::from_ast(loc, e))
    //         // .unwrap();
    //         // Ok(())
    //     })
    // }

    // pub fn pop_all_params(&mut self) -> &mut Self {
    //     self.add_node(|ast|{
    //         ast.pop_all_params();
    //         Ok(())
    //     })
    // }

    pub fn pop_params(&mut self, params_num:usize,loc:Loc) -> &mut Self {


        self.add_node(move|ast|{
            ast.pop_params(params_num,loc).map_err(|e|BuilderError::from_ast(loc, e))
            // .unwrap();
            // Ok(())
        })
    }

    pub fn func_start<P:IntoIterator<Item=&'a str>>(&mut self,
        // params:Vec<&'a str>,
        params:P,
        variadic:bool,
        name: Option<&'a str>,loc:Loc
    ) -> &mut Self
    {

        let params=params.into_iter().collect::<Vec<_>>();
        // self.add_node(BuilderNodeType::FuncStart(params,variadic))


        self.add_node(move|ast|{
            ast.func_start(params.clone(), variadic,name,loc).map_err(|e|BuilderError::from_ast(loc, e))
            // .unwrap();
            // Ok(())
        })

    }

    pub fn func_end(&mut self,loc:Loc) -> &mut Self {
        // self.add_node(BuilderNodeType::FuncEnd)


        self.add_node(move|ast|{
            ast.func_end().map_err(|e|BuilderError::from_ast(loc, e))
            // .unwrap();
            // Ok(())
        })
    }

    pub fn include(&mut self,n:&'a str,loc:Loc,  ) -> &mut Self {
        // self.add_node(BuilderNodeType::Include(n))
        self.add_node(move|ast|{
            ast.include(n,loc);
            Ok(())
        })
    }
    pub fn eval_func<F>(&mut self, func : F,) -> &mut Self
    where
        F:Fn(&mut Builder<'a,T,E>)->Result<(),BuilderError<E>>+'a,
    {
        self.eval_func_with_flags(func, [])
    }
    pub fn eval_func_with_flags<F,D>(&mut self, func : F,flags:D) -> &mut Self
    where
        F:Fn(&mut Builder<'a,T,E>)->Result<(),BuilderError<E>>+'a,
        D: IntoIterator<Item=(&'a str,usize)>,
    {
        let flags= flags.into_iter().collect();
        self.temp_stk.push(BuilderNodeType::EvalFunc{func:Box::new(func),data: flags});
        self
    }

    pub fn eval(&mut self, primitive : T) -> &mut Self {
        self.eval_with_flags(primitive, [])
    }
    pub fn eval_with_flags<D>(&mut self, primitive : T,flags:D) -> &mut Self
    where
        D: IntoIterator<Item=(&'a str,usize)>,
    {
        let flags= flags.into_iter().collect();
        self.temp_stk.push(BuilderNodeType::EvalPrimitive{primitive,data: flags});
        self
    }



    // ===

    pub fn generate_ast(&mut self,
        ast :&mut Ast<'a>,
        mut callback:impl FnMut (&mut Builder<'a,T,E>,T) -> Result<(),BuilderError<E>>+'a,

    ) -> Result<(),BuilderError<E>> {

        let mut working_stk = self.temp_stk.drain(0..).rev().collect::<Vec<_>>();

        while let Some(node)=working_stk.pop() {
            match node {
                // BuilderNodeType::SetLoc(loc) => {
                //     ast.set_loc(loc);
                // }
				BuilderNodeType::Ast(x)=>{
                    // self.nodes.push((x,self.cur_loc));
                    x(ast)?;
                }
                BuilderNodeType::EvalPrimitive{ primitive, data }=> {
                    let mut last_flags=data;
                    // self.cur_flags=data;
                    std::mem::swap(&mut self.cur_flags, &mut last_flags);

                    // //google says so
                    // let saved_loc = self.cur_loc;
                    // self.cur_loc = node.loc;

                    //
                    callback(self,primitive)?;

                    // //google says so
                    // self.cur_loc = saved_loc;

                    //
                    // self.cur_flags.clear();
                    self.cur_flags=last_flags;
                }
                BuilderNodeType::EvalFunc{ func, data }=> {
                    let mut last_flags=data;
                    std::mem::swap(&mut self.cur_flags, &mut last_flags);

                    // //google says so
                    // let saved_loc = self.cur_loc;
                    // self.cur_loc = node.loc;

                    //
                    func(self)?;

                    // //google says so
                    // self.cur_loc = saved_loc;

                    //
                    self.cur_flags=last_flags;
                }
            }

            working_stk.extend(self.temp_stk.drain(0 ..).rev());
        }

        // //
        // let mut nodes=self.nodes.drain(0 ..).rev().collect::<Vec<_>>();

        // // for node in nodes
        // while let Some((node,loc))=nodes.pop()
        // {
        //     // self.temp_stk_last_len=None;
        //     ast.set_cur_loc(loc);
        //     node(ast)?;
        // }

        Ok(())
    }
}
