

// use super::super::super::build::*;
use super::node_type::*;


#[derive(Debug,Clone)]
pub struct LirNode<'a> {
    pub node_type : LirNodeType<'a>,

    pub local_refs: Vec<bool>, // length == local_decls_num; true if MakeStackVarRef is needed
    pub local_stack_inds: Vec<usize>, // populated in calc_stack //local's ind on the stack

    pub last_stack_size : usize, //size before locals etc declared?
    pub stack_size : usize, //size after locals etc declared

    pub children : Vec<usize>,

    pub parent : Option<usize>,
    pub child_ind : usize,
    pub depth : usize,
    pub env_comp_slots: Vec<usize>,
}

impl<'a> LirNode<'a> {
    pub fn new(node_type:LirNodeType<'a>, parent:Option<usize>, child_ind:usize,depth:usize) -> Self {
        Self {
            node_type,
            parent,
            child_ind,
            depth,
            children : Vec::new(),
            local_refs: Default::default(),
            local_stack_inds: Default::default(),
            stack_size:0,
            last_stack_size:0,
            env_comp_slots: Vec::new(),
        }
    }
}