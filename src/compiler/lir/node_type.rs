

// use super::super::super::common::{*,instruction::JmpCond};
use super::super::super::build::*;
use super::misc::*;
// use crate::primitive_types::{IntVal,FloatVal};

#[derive(Debug,Clone,Copy)]
pub enum LirNodeType<'a> {
    Root,
    Block {label:Option<&'a str>,loc:Loc,},

    Function{
        func_ind:usize,
        // params_num:usize, //replace with params ? no because params would include the variadic name, which isn't counted in params_num
        // captures_num:usize, //todo remove, can just be calculated from captured_params ? no because it also includes captured locals?
        // params:Vec<&'a str>,
        // captured_params:BTreeSet<usize>, //param_inds
        // variadic:bool,
        loc: Loc,
    },

    // FunctionInstance{func_node_ind:usize,captures_num:usize}, //lambda_lir_node_ind,captures_num

    ToBlockStart{
        // cond:Option<bool>,
        cond:JmpCond,
        block_node_ind:usize,
        // pop_params:usize,
        pop_params: usize,
        loc: Loc,
    },
    ToBlockEnd{
        // cond:Option<bool>,
        cond:JmpCond,
        block_node_ind:usize,
        // pop_params:usize,
        pop_params: usize,
        loc: Loc,
    },

    DeclVar { local_ind: usize, loc: Loc },

    // GotoVar{go_var_ind:usize,anon_id:Option<usize>},
    Goto{
        // // label:&'a str,anon_id:Option<usize>,
        // name:SymbolId<'a>,
        cond:JmpCond,label_node_ind:Option<usize>,
        loc: Loc,

        id: usize, //google new
        pop_params: usize,
    },
    // GotoUp{label:&'a str,anon:bool,},
    // GotoDown{label:&'a str,anon:bool,},
    Label{
        // // label:&'a str,anon_id:Option<usize>,
        // name:SymbolId<'a>,
        id: usize, //google new
        loc: Loc,
    },

    ResultNil,
    ResultVoid,
    ResultFloat(f64), //FloatVal
    ResultInt(i64), //IntVal
    ResultBool(bool),
    ResultString{
        val:&'a str,
        loc: Loc,
    },
    ResultVararg,


    //
    StackSwap{loc: Loc,},
    StackRotRight{loc: Loc,},
    StackRotLeft{loc: Loc,},
    StackPush{loc: Loc,},
    StackDup{loc: Loc,},
    StackPop{amount:usize,loc: Loc,},

    // GetStackVar{stack_var:LirStackVar, deref_on_ref:bool, name:Option<&'a str>}, //var,deref_on_ref

    //
    // GetGlobalVarRef{name:&'a str},

    //
    // CallMethod{
    //     name:&'a str,params_num:usize,
    //     const_fallback: bool,
    //     is_tail: bool, //gooogle says so
    //     loc: Loc,
    // },
    // TryCallMethod{
    //     name:&'a str,params_num:usize,
    //     is_tail: bool, //gooogle says so
    //     loc: Loc,
    // },
    // CallMethodOrResult{name:&'a str,params_num:usize},
    // CallField{params_num:usize, },
    // HasMethod{name:&'a str,},
    CallResult{
        params_num:usize, call_name: Option<&'a str>,
        is_tail: bool, //gooogle says so
        // is_try: bool,
        loc: Loc,
        pop_params:bool,
        use_method: bool,
        use_result: bool,
        throw_error: bool,
    },

    //
    Include{
        name:&'a str,
        loc: Loc,
    },


    // // DeclGlobalVar{name:&'a str},
    // // DeclLocalVar{name:&'a str, local_ind:usize}, //, captured:bool
    // // DeclLocalVararg{name:&'a str, local_ind:usize}, //, captured:bool

    // // GetStackVar{stack_var:LirStackVar, deref_on_ref:bool, name:&'a str}, //var,deref_on_ref
    // // GetGlobalVar(&'a str),

    // // SetStackVar{stack_var:LirStackVar, name:&'a str},
    // // SetGlobalVar(&'a str),

    // // CallStackVar{stack_var:LirStackVar,params_num:usize, name:&'a str},
    // // CallGlobal{name:&'a str,params_num:usize},

    // // DeclGlobalVar{name:&'a str,},
    // // DeclParamVar{name:&'a str,func_ind:usize,param_ind:usize,},
    // // Local{local_ind:usize,},

    // DeclVarStart{
    //     // name:&'a str,decl:LirDeclVar,anon_id:Option<usize>
    //     local_ind: usize,
    // }, //the anon_id is actually an id for each "cmd" used,
    // DeclVarEnd{
    //     // name:&'a str,decl:LirDeclVar,anon_id:Option<usize>
    //     local_ind: usize,
    // },
    GetVar{
        // // name:&'a str,anon_id:Option<usize>,
        // name:SymbolId<'a>,
        var:LirAccessVar<'a>,
        allow_undefined:bool,
        loc: Loc,

    }, //,no_deref:bool
    SetVar{
        // // name:&'a str,anon_id:Option<usize>,
        // name:SymbolId<'a>,
        var:LirAccessVar<'a>,
        // // is_init:bool, //google // from decl init
        // ignore_const:bool,
        // is_writeback:bool, //google
        allow_void:bool,
        loc: Loc,
    },
    // CallVarOrMethod{
    //     name:&'a str,
    //     // anon_id:Option<usize>,
    //     params_num:usize,var:LirAccessVar,
    //     is_tail: bool, //gooogle says so
    //     loc: Loc,
    // },

    // GetVarOrCallMethod{
    //     name:&'a str,
    //     var:LirAccessVar,
    //     is_tail: bool, //gooogle says so
    //     loc: Loc,
    // },
    // //
    // //for dynamic scoping ...
    // // ScopePush,
    // // ScopePop,
    // //ScopeVar(&'a str), //name

    // // SetField{is_field_symbol:bool,is_last: bool},
    // // GetField{is_field_symbol:bool},

    ResolveMethod {
        name: &'a str,
        params_num: usize,
        loc: Loc,
    },
    // MethodError {
    //     name: &'a str,
    //     params_num: usize,
    //     is_global_fallback: bool,
    //     loc: Loc,
    // },
    CopyResult {
        loc: Loc,
    },
    CopyStackOffset {
        stack_offset: usize,
        check_method: bool,
        loc: Loc,
    },
}

