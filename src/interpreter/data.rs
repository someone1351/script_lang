
// use std::any::{Any,TypeId};
// use std::collections::BTreeMap;

// use crate::{Custom, GcTraversable};

// use crate::custom_data::*;

use std::sync::{Arc, Mutex, Weak};

use crate::BuildVal;

// use super::super::common::*;
// use super::custom::*;
// use super::error::*;
use super::value::*;
// use super::gc_scope::*;

pub struct Vararg;

// #[derive(Clone)]
// pub struct GlobalAccessRef{
//     pub name:StringVal,
//     pub var:Value,
// }

// impl GcTraversable for GlobalAccessRef {
//     fn traverser<'a>(&'a self) -> Box<dyn Iterator<Item=GcValue>+'a> {
//         Box::new([&self.var].into_iter().filter_map(|v|v.gc_value()))
//     }
// }
//??? todo make fields read only, because sometimes used as unmanaged, and dont want things being added to it??

// #[derive(Clone)]
#[derive(Clone)]
pub struct Closure {
    // pub captures : Vec<Value>,
    pub build:BuildVal,
    pub func_ind:usize,
    pub env: Option<EnvRef>,
}

//not needed if not using gc
// impl GcTraversable for Closure {
//     fn traverser<'a>(&'a self) -> Box<dyn Iterator<Item=GcValue>+'a> {
//         // Box::new(self.captures.iter().filter_map(|v|v.gc_value()))
//         Box::new([self].into_iter().filter_map(|v| v.gc_value()))
//     }
// }

impl GcTraversable for Value {
    fn traverser<'a>(&'a self) -> Box<dyn Iterator<Item=GcValue>+'a> {
        Box::new([self].into_iter().filter_map(|v|v.gc_value()))
    }
}


pub struct Env {
    pub parent: Option<Arc<Env>>,
    pub slots: Box<[Mutex<Value>]>,
}
impl Env {
    pub fn new(slots_num: usize, parent: Option<Arc<Env>>) -> Arc<Self> {
        let slots = (0..slots_num)
            .map(|_| Mutex::new(Value::Undefined))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Arc::new(Self { parent, slots })
    }

    pub fn ancestor(self: &Arc<Self>, upvalues_depth: usize) -> &Arc<Self> {
        let mut cur = self;
        for _ in 0..upvalues_depth {
            cur = cur.parent.as_ref().expect("invalid upvalues_depth");
        }
        cur
    }
}
#[derive(Clone)]
pub enum EnvRef {
    Strong(Arc<Env>),
    Weak(Weak<Env>),
}

impl EnvRef {
    pub fn to_weak(&self) -> Self {
        match self {
            Self::Strong(arc) => Self::Weak(Arc::downgrade(arc)),
            Self::Weak(w) => Self::Weak(w.clone()),
        }
    }

    pub fn to_strong(&self) -> Option<Self> {
        match self {
            Self::Strong(arc) => Some(Self::Strong(arc.clone())),
            Self::Weak(w) => w.upgrade().map(Self::Strong),
        }
    }

    pub fn as_strong_arc(&self) -> Option<Arc<Env>> {
        match self {
            Self::Strong(arc) => Some(arc.clone()),
            Self::Weak(w) => w.upgrade(),
        }
    }
}