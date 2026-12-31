
use std::sync::{Arc, Mutex, Weak};
use crate::BuildVal;
use super::value::*;

pub struct Vararg;

#[derive(Clone)]
pub struct Closure {
    pub build:BuildVal,
    pub func_ind:usize,
    pub envs: Box<[EnvRef]>,
}

impl GcTraversable for Value {
    fn traverser<'a>(&'a self) -> Box<dyn Iterator<Item=GcValue>+'a> {
        Box::new([self].into_iter().filter_map(|v|v.gc_value()))
    }
}

pub struct Env {
    pub slots: Box<[Mutex<Value>]>,
}
impl Env {
    pub fn new(slots_num: usize) -> Arc<Self> {
        let slots = (0..slots_num).map(|_| Mutex::new(Value::Undefined)).collect::<Vec<_>>().into_boxed_slice();
        Arc::new(Self { slots })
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