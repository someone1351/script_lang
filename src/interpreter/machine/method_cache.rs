use std::collections::HashMap;

use crate::{
    BuildT, CoreType,  Value,
    interpreter::lib_scope::{LibScope, MethodEntry, ParamSlice, ParamStamp},
};

pub const INLINE_CACHE_BITS: usize = 9;
pub const INLINE_CACHE_SIZE: usize = 1 << INLINE_CACHE_BITS; // 512 slots
pub const INLINE_CACHE_MASK: usize = INLINE_CACHE_SIZE - 1;
pub const INLINE_CACHE_MAX_PARAMS: usize = 4;

pub struct InlineCacheSlot<C: CoreType> {
    pub build_ptr: usize,
    pub instr_pos: usize,
    pub params_len: u8,
    pub stamps: [ParamStamp; INLINE_CACHE_MAX_PARAMS],
    // Points into `LibScope<C>` (which outlives `Machine<'a, C>` for `'a`).
    // Null when the slot is empty.
    pub entry: *const MethodEntry<C>,
}

impl<C: CoreType> Clone for InlineCacheSlot<C> {
    fn clone(&self) -> Self {
        Self {
            build_ptr: self.build_ptr,
            instr_pos: self.instr_pos,
            params_len: self.params_len,
            stamps: self.stamps,
            entry: self.entry,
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
            entry: std::ptr::null(),
        }
    }
}

pub struct MethodCache<C: CoreType> {
    build_method_ids: HashMap<usize, Vec<Option<usize>>>,
    inline_cache: Vec<InlineCacheSlot<C>>,
}

impl<C: CoreType> Default for MethodCache<C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<C: CoreType> MethodCache<C> {
    pub fn new() -> Self {
        Self {
            build_method_ids: HashMap::new(),
            inline_cache: vec![InlineCacheSlot::default(); INLINE_CACHE_SIZE],
        }
    }

    #[allow(unused)]
    pub fn clear(&mut self) {
        self.build_method_ids.clear();
        self.inline_cache.fill(InlineCacheSlot::default());
    }

    #[inline]
    pub fn inline_cache_slot_ind(build_ptr: usize, instr_pos: usize) -> usize {
        ((build_ptr >> 4).wrapping_mul(2654435761) ^ instr_pos) & INLINE_CACHE_MASK
    }

    #[inline]
    pub fn resolve_build_method_id(
        &mut self,
        lib_scope: &LibScope<C>,
        build: &BuildT,
        symbol_ind: usize,
    ) -> Option<usize> {
        let build_ptr = build.as_ptr_usize();
        let sym_idx = symbol_ind ;

        if let Some(ids) = self.build_method_ids.get(&build_ptr) {
            return ids.get(sym_idx).copied().flatten();
        }

        let mapped: Vec<Option<usize>> = build
            .symbols
            .iter()
            .map(|sym| lib_scope.get_method_id(sym.as_str()))
            .collect();
        let res = mapped.get(sym_idx).copied().flatten();
        self.build_method_ids.insert(build_ptr, mapped);
        res
    }

    #[inline]
    pub fn get<'a>(
        &mut self,
        lib_scope: &'a LibScope<C>,
        build: &BuildT,
        instr_pos: usize,
        symbol_ind: usize,
        reversed_params: &[Value],
    ) -> Option<&'a MethodEntry<C>> {
        let params_num = reversed_params.len();
        let param_slice = ParamSlice::Reversed(reversed_params);

        if params_num <= INLINE_CACHE_MAX_PARAMS {
            let stamps = LibScope::<C>::stamp_params::<INLINE_CACHE_MAX_PARAMS>(param_slice)?;
            let build_ptr = build.as_ptr_usize();
            let slot_ind = Self::inline_cache_slot_ind(build_ptr, instr_pos);
            let slot = &self.inline_cache[slot_ind];

            if !slot.entry.is_null()
                && slot.build_ptr == build_ptr
                && slot.instr_pos == instr_pos
                && slot.params_len as usize == params_num
                && slot.stamps[..params_num] == stamps[..params_num]
            {
                // SAFETY: `slot.entry` was obtained from `lib_scope` (`&'a LibScope<C>`),
                // which is borrowed immutably for the entire lifetime `'a` of `Machine<'a, C>`.
                return Some(unsafe { &*slot.entry });
            }

            let method_id = self.resolve_build_method_id(lib_scope, build, symbol_ind)?;
            let entry = lib_scope.get_method_entry_ref_by_id(method_id, param_slice)?;

            self.inline_cache[slot_ind] = InlineCacheSlot {
                build_ptr,
                instr_pos,
                params_len: params_num as u8,
                stamps,
                entry: entry as *const MethodEntry<C>,
            };

            Some(entry)
        } else {
            let method_id = self.resolve_build_method_id(lib_scope, build, symbol_ind)?;
            lib_scope.get_method_entry_ref_by_id(method_id, param_slice)
        }
    }
}
