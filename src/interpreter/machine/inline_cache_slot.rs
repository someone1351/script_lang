
use std::sync::Arc;

use crate::{interpreter::lib_scope::{MethodEntry, ParamStamp}, CoreType};

pub const INLINE_CACHE_BITS: usize = 9;
pub const INLINE_CACHE_SIZE: usize = 1 << INLINE_CACHE_BITS; // 512 slots
pub const INLINE_CACHE_MASK: usize = INLINE_CACHE_SIZE - 1;
pub const INLINE_CACHE_MAX_PARAMS: usize = 4;

//google says so
// #[derive(Clone)]
pub struct InlineCacheSlot<C: CoreType> {
    pub build_ptr: usize,
    pub instr_pos: usize,
    pub params_len: u8,
    pub stamps: [ParamStamp; INLINE_CACHE_MAX_PARAMS],
    pub entry: Option<Arc<MethodEntry<C>>>,
}

impl<C: CoreType> Clone for InlineCacheSlot<C> {
    fn clone(&self) -> Self {
        Self {
            build_ptr: self.build_ptr,
            instr_pos: self.instr_pos,
            params_len: self.params_len,
            stamps: self.stamps,
            entry: self.entry.clone(),
        }
    }
}
impl<C: CoreType> Default for InlineCacheSlot<C> {
    fn default() -> Self {
        Self {
            build_ptr: 0,
            instr_pos: usize::MAX,
            params_len: 0,
            stamps: [ParamStamp::EMPTY; INLINE_CACHE_MAX_PARAMS],
            entry: None,
        }
    }
}
