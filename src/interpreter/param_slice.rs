//google says so (all below)

use crate::Value;

pub const MAX_STACK_HASH_PARAMS: usize = 16;

#[derive(Clone, Copy)]
pub enum ParamSlice<'a> {
    Forward(&'a [Value]),
    Reversed(&'a [Value]),
}

impl<'a> ParamSlice<'a> {
    #[inline]
    pub fn len(&self) -> usize {
        match self {
            Self::Forward(s) | Self::Reversed(s) => s.len(),
        }
    }

    #[inline]
    pub fn get(&self, i: usize) -> &'a Value {
        match self {
            Self::Forward(s) => &s[i],
            Self::Reversed(s) => &s[s.len() - 1 - i],
        }
    }
}
