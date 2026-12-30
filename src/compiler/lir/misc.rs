
// #[derive(Debug,Clone)]
// pub struct LirCapture<'a> {
//     // // pub name : &'a str,
//     // pub name : SymbolId<'a>,
//     pub var : LirAccessVar<'a>,
//     pub stack_ind : usize,
//     pub is_ref: bool, //google
// }

#[derive(Debug,Clone)]
pub struct LirFuncParam<'a> {
    pub name : &'a str,
    // // pub captured : bool,
    pub stack_ind : usize,
    // // pub modified : bool, //never used?
    // pub is_ref: bool, //google new
}

#[derive(Debug,Clone)]
pub struct LirFunc<'a> {
    pub params:Vec<LirFuncParam<'a>>,
    pub variadic:bool,
    // pub captures : Vec<LirCapture<'a>>,
    pub node_ind:usize,
    pub name: Option<&'a str>,

    pub has_env: bool,
    // pub env_stack_ind: usize,
}


// #[derive(Debug,Clone,Copy)]
// pub enum LirDeclVar {
//     // Uninit,

//     //only used for global decls ie ones predefined outside cur script aren't going to be recognised at compile time
//     // Global,

//     //only used for (var somedecl _) where somedecl matches cur func param name in root of the func, ie not in a block etc,
//     Param{func_ind:usize,param_ind:usize,},

//     Local{
//         node_ind:usize, //not needed, but was prev for reused vars

//         local_ind:usize,
//     },
//     // Vararg{local_ind:usize,},
// }

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum LirAccessVar<'a> { //
    // None
    //     { node_ind: usize, local_ind: usize } //google new
    //     ,
    // // OuterGlobal,
    // Global, //{name:&'a str}, //in env
    // // GlobalDecl,
    // // Global(&'a str),
    Param{
        // stack_param_ind:usize, //todo remove, just calc from param_ind
        func_ind:usize,
        param_ind:usize,
    },
    // Vararg {
    //     local_stack_ind:usize,
    //     node_ind:usize,
    //     // func_node_index:usize,
    // },
    Local{
        // // local_stack_ind:usize,
        node_ind:usize,
        local_ind : usize,
        // // anon : bool,
    },
    // Capture{ //aka capture param, an additional param representing captured variables (from outside func scope) to funcs
    //     func_ind:usize,
    //     capture_ind:usize,
    // }, //refers to capture "param" (not a param or a local var in the current scope that has been captured) that is passed to a func

    Env {
        owner_node: usize,
        slot_ind: usize,
    },

    Const {
        // name_ind: Option<usize>,
        name:&'a str,

    },
}


// #[derive(Copy,Debug,Clone,PartialEq,Eq,Hash)]
// pub struct VarName<'a> {
//     pub name : &'a str,
//     pub anon_id : Option<usize>,
// }

// #[derive(Debug,Clone)]
// pub struct LirLocalDecl<'a> {
//     // pub name : &'a str,
//     // pub anon : bool,
//     // pub name : VarName<'a>,
//     pub name : SymbolId<'a>,
//     pub captured : bool,
//     pub modified: bool, //google
//     pub stack_ind : usize,

//     pub no_writeback: bool, //google
//     pub has_writeback: bool, //google
// }

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct AnonId(pub usize);

#[derive(Default, Debug, Clone)]
pub struct AnonIdGen(usize);

impl AnonIdGen {
    pub fn new() -> Self {
        Self(0)
    }

    pub fn next_id(&mut self) -> AnonId {
        let id = AnonId(self.0);
        self.0 += 1;
        id
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SymbolId<'a> {
    Named(&'a str),
    Anon(AnonId),
    AnonNamed(AnonId, &'a str),
}

impl<'a> SymbolId<'a> {
    pub fn is_anon(&self) -> bool {
        match self {
            SymbolId::Named(..) => false,
            SymbolId::Anon(..) => true,
            SymbolId::AnonNamed(..) => true,
        }
    }
}

impl std::fmt::Display for SymbolId<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SymbolId::Named(name) => write!(f, "{name}"),
            SymbolId::Anon(id) => write!(f, "<anon#{}>", id.0),
            SymbolId::AnonNamed(id, name) => write!(f, "<anon#{}:{name}>", id.0),

            // SymbolId::AnonSub(id, sub) => write!(f, "<anon#{}.{sub}>", id.0),
        }
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackState {
    pub locals: usize,
    pub pushed: usize,
}

impl StackState {
    #[inline]
    pub fn total(self) -> usize {
        self.locals + self.pushed
    }
}
