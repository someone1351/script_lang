

// use super::super::super::build::*;
use super::node_type::*;


#[derive(Debug,Clone)]
pub struct LirNode<'a> {
    pub node_type : LirNodeType<'a>,

    // // pub last_stack_size : usize,
    // // pub stack_size : usize,
    // // pub relative_stack_var_size : usize,
    // // pub relative_stack_push_size : usize,

    // // pub local_node_inds : Vec<usize>, //[node_ind]
    // // pub local_decl_inds : HashMap<usize,usize>, //[node_ind]=body_local_ind
    // pub local_decls : Vec<LirLocalDecl<'a>>,

    //google new
    pub local_refs: Vec<bool>, // length == local_decls_num; true if MakeStackVarRef is needed
    pub local_stack_inds: Vec<usize>, // populated in calc_stack //local's ind on the stack

    //
    // pub stack_pushed_num : usize,
    pub last_stack_size : usize, //size before locals etc declared?
    pub stack_size : usize, //size after locals etc declared

    pub children : Vec<usize>,

    pub parent : Option<usize>,
    pub child_ind : usize,
    // pub prev_sibling : Option<usize>,
    // pub next_sibling : Option<usize>,


    pub depth : usize,
    // pub loc : Loc,

    pub env_slots_num: usize,
    // pub env_local_ind: Option<usize>,
}

impl<'a> LirNode<'a> {
    pub fn new(node_type:LirNodeType<'a>, parent:Option<usize>, child_ind:usize,
        // loc : Loc,
        depth:usize) -> Self
    {
        Self {
            node_type,
            parent,
            child_ind,
            // next_sibling : None,
            depth,
            // loc,

            children : Vec::new(),

            // // local_node_inds : Vec::new(),
            // // local_decl_inds : HashMap::new(),
            // local_decls : Vec::new(),

            local_refs: Default::default(),
            local_stack_inds: Default::default(),

            // stack_pushed_num: 0,
            stack_size:0,
            last_stack_size:0,


            // last_stack_size : 0,
            // stack_size : 0,
            // relative_stack_var_size : 0,
            // relative_stack_push_size : 0,

            env_slots_num: 0,
            // env_local_ind: None,
        }
    }
}