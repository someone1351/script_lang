//google says so (all below)


use std::borrow::Borrow;
use std::hash::{Hash, Hasher};

use crate::interpreter::lib_scope::hash_arg::HashArg;

// 3. HashMap key for exact/wildcard/variadic method signatures
#[derive(Debug, Clone,  PartialEq, Eq)]
pub struct MethodKey {
    pub name: String,
    pub args: Vec<HashArg>,
    pub variadic: bool,
}


impl MethodKey {
    pub fn new(name: impl Into<String>, args: Vec<HashArg>, variadic: bool) -> Self {
        Self {
            name: name.into(),
            args,
            variadic,
        }
    }

    pub fn as_ref(&self) -> MethodKeyRef<'_> {
        MethodKeyRef {
            name: self.name.as_str(),
            args: self.args.as_slice(),
            variadic: self.variadic,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodKeyRef<'a> {
    pub name: &'a str,
    pub args: &'a [HashArg],
    pub variadic: bool,
}

impl<'a> MethodKeyRef<'a> {
    pub fn new(name: &'a str, args: &'a [HashArg], variadic: bool) -> Self {
        Self {
            name,
            args,
            variadic,
        }
    }
}

// === Manual Hash impls (must match `dyn MethodLookup` field-for-field) ===

impl Hash for MethodKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.as_str().hash(state);
        self.args.as_slice().hash(state);
        self.variadic.hash(state);
    }
}

impl Hash for MethodKeyRef<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
        self.args.hash(state);
        self.variadic.hash(state);
    }
}

// === Safe Borrow<dyn MethodLookup> bridge (avoids unsafe pointer casts) ===

pub trait MethodLookup {
    fn as_key_ref(&self) -> MethodKeyRef<'_>;
}

impl MethodLookup for MethodKey {
    fn as_key_ref(&self) -> MethodKeyRef<'_> {
        self.as_ref()
    }
}

impl MethodLookup for MethodKeyRef<'_> {
    fn as_key_ref(&self) -> MethodKeyRef<'_> {
        *self
    }
}

impl PartialEq for dyn MethodLookup + '_ {
    fn eq(&self, other: &Self) -> bool {
        self.as_key_ref() == other.as_key_ref()
    }
}

impl Eq for dyn MethodLookup + '_ {}

impl Hash for dyn MethodLookup + '_ {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_key_ref().hash(state);
    }
}

impl<'a> Borrow<dyn MethodLookup + 'a> for MethodKey {
    fn borrow(&self) -> &(dyn MethodLookup + 'a) {
        self
    }
}
