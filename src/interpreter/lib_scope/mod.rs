
use std::collections::HashMap;
use std::sync::Arc;

// use parking_lot::Mutex;

use crate::interpreter::lib_scope::arg::Arg;
use crate::interpreter::lib_scope::fast_any_shape::classify_fast_any_shape;
use crate::interpreter::lib_scope::fast_any_shape::FastAnyShape;
// use crate::interpreter::lib_scope::arg_node::ArgNode;
use crate::interpreter::lib_scope::hash_arg::HashArg;
pub use crate::interpreter::lib_scope::method_entry::MethodEntry;
use crate::interpreter::lib_scope::method_input::MethodInput;
use crate::interpreter::lib_scope::method_key::MethodKey;
use crate::interpreter::lib_scope::method_key::MethodKeyRef;
use crate::interpreter::lib_scope::method_key::MethodLookup;
use crate::interpreter::lib_scope::method_meta::MethodMeta;
pub use crate::interpreter::lib_scope::method_type::MethodType;
pub use crate::interpreter::lib_scope::param_stamp::ParamStamp;
use crate::BuildVal;
use crate::CoreType;

use crate::StringVal;


// use super::super::common::*;
use super::libs;
// use super::var_scope::*;
use super::error::*;
use super::func_context::*;
use super::value::*;
// use super::machine::*;
// use super::data::*;

mod arg;
mod fast_any_shape;
mod hash_arg;
mod method;
mod method_entry;
mod method_input;
mod method_key;
mod method_type;
mod method_meta;
mod param_stamp;
mod param_slice;

pub use param_slice::*;
pub use method::Method;
/*
* have option to use method as get_field or not ?

TODO
* add num() ?
* allow specific float/int types eg .int_type::<i32>()

* allow i32 custom to be read as int param
*/

/*
[params_num][method_name][params]=[]
[method_name][params_num][params]=[]
[method_name][params]=[]


* hash by method name
** then by params num
*** or can just hash a vec of param types?
** then by param types
** then have vec of methods matching that

* hash all customs (mut,immut) as custom
** then store customs in vec,
*** sorted by containing most muts to less
*** just check the mut params against the input params
** check in order: custom_ref_mut, custom_mut, custom_ref, custom
*** is custom_mut needed?
**** since mut is used primararily as a way to modify a custom in place
**** can rename custom_mut_ref => custom_mut, custom_ref => custom, custom => custom_copy
***** or just custom_mut_ref => custom_mut
****** so its just custom_mut, custom_ref, custom
** how to handle custom any?
*** are they even needed?

** also store ones with any at the back, the more anys, the further back
*** what about custom_any_mut?
**** would need to priortise above typed immut
**** get rid of the mut anys?
***** what are they needed for anyway?


* if method has variadic, is it optional or atleast one param must be avail for it?
* in method_input, varidic is the last param? think so

* could limit any params to the end, so can hash first params
** could make any's like variadic, and specified at the end
*** only problem is can't have .or_any()
** what about infix methods eg add(any,string), add(string,any)
*** could have special case for 2 param methods, with any as first
* for methods with variadic that are optional, can store node search at end of it?

*/

/*

* remove custom_mut, not needed, probably rename custom_mut_ref to custom_mut
* hash all customs (mut,ref,copy) as custom
* for hashed params, have vec of methods
** have vec containing muts, another containing refs
** sort them by most muts num then most refs num
** match method in order of sorted

* for each optional argument,
** for i in 0..params_num-optional_start {for j in 0 .. i { .. }}

    params(3) = param0 optional_start(1) param1 param2
        (param0)
        (param0,param1)
        (param,param1,param2)
    params(3) = optional_start(0) param0 param1 param2
        ()
        (param0)
        (param0,param1)
        (param,param1,param2)
    params(3) = param0 param1 param2 optional_start(3)
        (param,param1,param2)

* need ways to limit any params,
** could return error on .end() if any params placed outside allowed places
*** but don't really want result on end() due to chaining further params sets
**** have different way of inputting params?
**** have .validate() at end?
** only allow anys at end
** only allow any at front when two params
* record prefix any's and postfix anys max num,
** maybe also the params num they are used in?
** and if used with variadic
*/

/*

* allow mut methods, but not callable from other methods?
*/

// pub const CALL_METHOD_ID: usize = 0;
pub const COPY_METHOD_ID: usize = 0;

#[derive(Clone)]
pub struct LibScope<C: CoreType> {
    //
    constants: HashMap<String, Value>,
    // methods : HashMap<String,usize>, //node_ind
    // // methods : HashMap<MethodInputType2,usize>, //node_ind
    // nodes : Vec<ArgNode<C>>,

    // // hashed_methods:HashMap<usize,HashMap<String,HashSet<HashedMethod,>>>,
    // hashed_methods:HashMap<String,HashMap<HashedParams,Vec<HashedMethod,>>>,

    //google says so
    name_to_id: HashMap<String, usize>,
    id_to_name: Vec<StringVal>,
    methods2: HashMap<MethodKey, Vec<Arc<MethodEntry<C>>>>,
    method_meta: Vec<MethodMeta>,
    fallback_methods: Vec<Vec<Arc<MethodEntry<C>>>>,
}

impl<C: CoreType> Default for LibScope<C> {
    fn default() -> Self {
        Self::new_full()
    }
}

impl<C: CoreType> LibScope<C> {
    pub fn new() -> Self {
        let mut scope = Self {
            constants: Default::default(),

            name_to_id: Default::default(),
            id_to_name: Default::default(),
            methods2: Default::default(),
            method_meta: Default::default(),
            fallback_methods: Default::default(),
        };

        // let call_id = scope.get_or_insert_method_id("call");
        let copy_id = scope.get_or_insert_method_id("copy");
        // debug_assert_eq!(call_id, CALL_METHOD_ID);
        debug_assert_eq!(copy_id, COPY_METHOD_ID);

        scope
    }
    pub fn new_full() -> Self {
        let mut lib_scope = Self::new();
        libs::register_all(&mut lib_scope);
        lib_scope
    }

    pub fn insert_constant(&mut self, n: &str, v: Value) {
        self.constants.insert(n.to_string(), v.clone_root());
    }

    pub fn get_constant(&self, n: &str) -> Option<Value> {
        self.constants.get(n).map(|x| x.clone_root())
    }

    pub fn get_method<'x, I>(
        &self,
        n: &str,
        params: I,
        // var_scope : &VarScope,
    ) -> Option<Method<C>>
    where
        I: IntoIterator<Item = &'x Value>,
    {
        // self.inner_get_method(n, params)

        //google says so
        // Backwards-compatible iterator wrapper if any external callers pass an iterator.
        let params: Vec<&'x Value> = params.into_iter().collect();
        // Convert to owned slice only if needed, or expose `get_method_slice` as primary
        let owned: Vec<Value> = params.into_iter().map(|v| v.clone_leaf()).collect();
        self.get_method_slice(n, ParamSlice::Forward(&owned))
    }

    // //
    // // pub fn method_mut<'m>(&'m mut self,name : &'m str,
    // //     // slot:usize
    // //     func:impl FnMut(FuncContext<C>)->Result<Value,MachineError> + 'static + Send + Sync
    // // ) -> MethodInput<'m,X> {
    // //     MethodInput {
    // //         lib_scope: self,
    // //         name,
    // //         method_type:MethodType::Mut(Arc::new(Mutex::new(func))),
    // //         args: Vec::new(),
    // //         optional_start: None,
    // //         // variadic: false,
    // //     }
    // // }

    pub fn methods<'m, const N: usize>(
        &'m mut self,
        names: [&'m str; N],
        func: impl Fn(FuncContext<C>) -> Result<Value, MachineError> + 'static + Send + Sync,
    ) -> MethodInput<'m, C> {
        MethodInput {
            lib_scope: self,
            names: names.to_vec(),
            // name,
            // input_type:MethodInputType::Method { name, },
            method_type: MethodType::NonMut(Arc::new(func)),
            args: Vec::new(),
            optional_start: None,
            // variadic: false,
        }
    }
    pub fn method<'m>(
        &'m mut self,
        name: &'m str,
        func: impl Fn(FuncContext<C>) -> Result<Value, MachineError> + 'static + Send + Sync,
    ) -> MethodInput<'m, C> {
        self.methods([name], func)
    }

    //google says so
    pub fn methods_build<'m, const N: usize>(
        &'m mut self,
        names: [&'m str; N],
        build: BuildVal,
        // func_ind: usize,
    ) -> MethodInput<'m, C> {
        MethodInput {
            lib_scope: self,
            names: names.to_vec(),
            method_type: MethodType::BuildFunc {
                build,
                // func_ind
            },
            args: Vec::new(),
            optional_start: None,
        }
    }

    //google says so
    pub fn method_build<'m>(
        &'m mut self,
        name: &'m str,
        build: BuildVal,
        // func_ind: usize,
    ) -> MethodInput<'m, C> {
        self.methods_build(
            [name],
            build,
            // func_ind
        )
    }

    //google says so (all below)

    pub fn get_or_insert_method_id(&mut self, name: &str) -> usize {
        if let Some(&id) = self.name_to_id.get(name) {
            return id;
        }
        let id = self.id_to_name.len();
        self.name_to_id.insert(name.to_string(), id);
        self.id_to_name.push(name.into());
        self.method_meta.push(MethodMeta::default());
        self.fallback_methods.push(Vec::new());
        id
    }

    pub fn get_method_entry_by_name(&self,
        method_name: &str,
        params: ParamSlice<'_>,
    ) -> Option<&MethodEntry<C>> {
        let method_id = self.get_method_id(method_name)?;
        self.get_method_entry_by_id(method_id, params)
    }
    #[inline]
    pub fn get_method_id(&self, name: &str) -> Option<usize> {
        self.name_to_id.get(name).copied()
    }

    #[inline]
    pub fn get_method_name(&self, method_id: usize) -> Option<&StringVal> {
        self.id_to_name.get(method_id)
    }

    #[inline]
    pub fn stamp_params<const N: usize>(params: ParamSlice<'_>) -> Option<[ParamStamp; N]> {
        let len = params.len();
        if len > N {
            return None;
        }
        let mut stamps = [ParamStamp::EMPTY; N];
        for i in 0..len {
            stamps[i] = ParamStamp::from_value(params.get(i))?;
        }
        Some(stamps)
    }

    fn upsert_arc_into_bucket(bucket: &mut Vec<Arc<MethodEntry<C>>>, entry: MethodEntry<C>) {
        let entry = Arc::new(entry);
        if let Some(existing) = bucket
            .iter_mut()
            .find(|e| e.args_path == entry.args_path && e.variadic == entry.variadic)
        {
            *existing = entry;
        } else {
            bucket.push(entry);
        }

        bucket.sort_by(|a, b| {
            let a_typed = a
                .args_path
                .iter()
                .filter(|x| !matches!(x, Arg::Any| Arg::AnyRef ))
                .count();
            let b_typed = b
                .args_path
                .iter()
                .filter(|x| !matches!(x, Arg::Any| Arg::AnyRef ))
                .count();

            b_typed
                .cmp(&a_typed)
                .then_with(|| {
                    b.custom_mut_ref_inds
                        .len()
                        .cmp(&a.custom_mut_ref_inds.len())
                })
                .then_with(|| b.custom_ref_inds.len().cmp(&a.custom_ref_inds.len()))
                .then_with(|| a.variadic.cmp(&b.variadic))
        });
    }

    fn insert_single_signature(
        &mut self,
        name: &str,
        slice: &[Arg],
        variadic: bool,
        func: MethodType<C>,
    ) {
        let method_id = self.get_or_insert_method_id(name);
        let interned_name = self.id_to_name[method_id].clone();
        let entry = MethodEntry::from_args_slice(slice, func, variadic,interned_name);

        if let Some(shape) = classify_fast_any_shape(slice) {
            let meta = &mut self.method_meta[method_id];

            match shape {
                FastAnyShape::TypedOnly => {}
                FastAnyShape::TrailingAny(k) => {
                    meta.max_postfix_any = meta.max_postfix_any.max(k);
                }
                FastAnyShape::LeadingSingleAny => {
                    meta.max_prefix_any = 1;
                }
                FastAnyShape::AllAny => {
                    meta.has_all_any = true;
                }
            }

            if variadic {
                if matches!(slice.last(), Some(Arg::Any| Arg::AnyRef )) {
                    meta.has_any_variadic = true;
                } else {
                    meta.has_typed_variadic = true;
                }
            }

            let hash_args: Vec<HashArg> = slice.iter().copied().map(HashArg::from_arg).collect();
            let key = MethodKey::new(method_id, hash_args, variadic);
            let bucket = self.methods2.entry(key).or_default();
            Self::upsert_arc_into_bucket(bucket, entry);
        } else {
            let bucket = &mut self.fallback_methods[method_id];
            Self::upsert_arc_into_bucket(bucket, entry);
        }
    }

    pub(super) fn inner_insert_method<T>(
        &mut self,
        n: &str,
        args: T,
        optional_start: Option<usize>,
        variadic: bool,
        func: MethodType<C>,
    ) where
        T: AsRef<[Arg]>,
    {
        let args = args.as_ref();

        if variadic {
            if args.is_empty() {
                return;
            }

            if let Some(opt_start) = optional_start {
                let max_prefix = opt_start.min(args.len() - 1);
                for len in max_prefix..args.len() {
                    self.insert_single_signature(n, &args[..len], false, func.clone());
                }
            }

            self.insert_single_signature(n, args, false, func.clone());
            self.insert_single_signature(n, args, true, func);
        } else {
            let start_len = optional_start.unwrap_or(args.len());
            for len in start_len..=args.len() {
                self.insert_single_signature(n, &args[..len], false, func.clone());
            }
        }
    }

    // === Method lookup ===
    pub fn get_method_slice(&self, n: &str, params: ParamSlice<'_>) -> Option<Method<C>> {
        let method_id = self.get_method_id(n)?;
        let entry = self.get_method_entry_ref_by_id(method_id, params)?;
        Some(Method {
            method_type: entry.method_type.clone(),
            args_path: entry.args_path.clone(),
        })
    }

    pub fn get_method_entry_by_id(
        &self,
        method_id: usize,
        params: ParamSlice<'_>,
    ) -> Option<&MethodEntry<C>> {
        let entry = self.get_method_entry_ref_by_id(method_id, params)?;
        // SAFETY/NOTE: If you still want an Arc for external callers, keep `lookup_arc_*` or use `get_method_entry_ref_by_id` internally.
        Some(entry)
    }

    pub fn get_method_entry_ref_by_id(
        &self,
        method_id: usize,
        params: ParamSlice<'_>,
    ) -> Option<&MethodEntry<C>> {
        if method_id >= self.method_meta.len() {
            return None;
        }

        let param_count = params.len();

        if param_count == 0 {
            if let Some(m) = self.lookup_bucket(method_id, &[], false, params) {
                return Some(m);
            }

            return self.lookup_fallback(method_id, params);
        }
        if param_count <= MAX_STACK_HASH_PARAMS {
            let mut typed_buf = [HashArg::Nil; MAX_STACK_HASH_PARAMS];
            let mut probe_buf = [HashArg::Nil; MAX_STACK_HASH_PARAMS];
            for i in 0..param_count {
                typed_buf[i] = HashArg::from_value(params.get(i))?;
            }
            self.inner_get_method_with_bufs(
                method_id,
                params,
                &typed_buf[..param_count],
                &mut probe_buf[..param_count],
            )
        } else {
            let mut typed_vec = Vec::with_capacity(param_count);
            for i in 0..param_count {
                typed_vec.push(HashArg::from_value(params.get(i))?);
            }
            let mut probe_vec = typed_vec.clone();
            self.inner_get_method_with_bufs(method_id, params, &typed_vec, &mut probe_vec)
        }
    }

    #[inline]
    fn lookup_bucket(
        &self,
        method_id: usize,
        args: &[HashArg],
        variadic: bool,
        params: ParamSlice<'_>,
    ) -> Option<&MethodEntry<C>> {
        let lookup = MethodKeyRef::new(method_id, args, variadic);
        let bucket = self.methods2.get(&lookup as &dyn MethodLookup)?;
        for entry in bucket {
            if entry.matches_mutability(params) {
                return Some(entry.as_ref());
            }
        }
        None
    }

    #[inline]
    fn lookup_fallback(
        &self,
        method_id: usize,
        params: ParamSlice<'_>,
    ) -> Option<&MethodEntry<C>> {
        let bucket = self.fallback_methods.get(method_id)?;
        for entry in bucket {
            if entry.matches_fallback(params) {
                return Some(entry.as_ref());
            }
        }
        None
    }

    fn inner_get_method_with_bufs(
        &self,
        method_id: usize,
        params: ParamSlice<'_>,
        typed_args: &[HashArg],
        probe_buf: &mut [HashArg],
    ) -> Option<&MethodEntry<C>> {
        let param_count = typed_args.len();
        let meta = self.method_meta[method_id];
        // 1. Non-variadic fast path
        if let Some(m) = self.lookup_bucket(method_id, typed_args, false, params) {
            return Some(m);
        }
        let max_post = meta.max_postfix_any.min(param_count.saturating_sub(1));
        if max_post > 0 {
            probe_buf.copy_from_slice(typed_args);
            for post in 1..=max_post {
                probe_buf[param_count - post] = HashArg::Any;
                if let Some(m) = self.lookup_bucket(method_id, probe_buf, false, params) {
                    return Some(m);
                }
            }
        }
        if meta.max_prefix_any == 1 && param_count >= 2 {
            probe_buf.copy_from_slice(typed_args);
            probe_buf[0] = HashArg::Any;
            if let Some(m) = self.lookup_bucket(method_id, probe_buf, false, params) {
                return Some(m);
            }
        }
        if meta.has_all_any {
            probe_buf.fill(HashArg::Any);
            if let Some(m) = self.lookup_bucket(method_id, probe_buf, false, params) {
                return Some(m);
            }
        }
        // 2. Variadic fast path
        if param_count >= 2 {
            if meta.has_typed_variadic {
                let tail_type = typed_args[param_count - 1];
                let mut split = param_count - 1;
                while split > 0 && typed_args[split - 1] == tail_type {
                    split -= 1;
                }
                for s in (split..=(param_count - 2)).rev() {
                    let prefix_slice = &typed_args[..=s];
                    if let Some(m) = self.lookup_bucket(method_id, prefix_slice, true, params) {
                        return Some(m);
                    }
                    if meta.max_prefix_any == 1 && s >= 1 {
                        let sub = &mut probe_buf[..=s];
                        sub.copy_from_slice(prefix_slice);
                        sub[0] = HashArg::Any;
                        if let Some(m) = self.lookup_bucket(method_id, sub, true, params) {
                            return Some(m);
                        }
                    }
                }
            }
            if meta.has_any_variadic {
                for s in (0..=(param_count - 2)).rev() {
                    let sub = &mut probe_buf[..=s];
                    sub[..s].copy_from_slice(&typed_args[..s]);
                    sub[s] = HashArg::Any;
                    if let Some(m) = self.lookup_bucket(method_id, sub, true, params) {
                        return Some(m);
                    }
                    if meta.max_prefix_any == 1 && s >= 1 {
                        sub[0] = HashArg::Any;
                        if let Some(m) = self.lookup_bucket(method_id, sub, true, params) {
                            return Some(m);
                        }
                    }
                }
            }
        }
        // 3. Fallback Vec
        self.lookup_fallback(method_id, params)
    }

}
/*
Method parameter hashing rules (fast path vs. fallback):

 - Type collapsing: `Custom(T)`, `CustomRef(T)`, and `CustomMutRef(T)` all hash as
   `HashArg::Custom(T)` and share a bucket sorted by `custom_mut_ref` -> `custom_ref` -> `custom`.
 - Allowed fast-path `Any` shapes:
   - `typed*` (0 `Any`s, including `[]`)
   - `typed* any+` (trailing `Any`s only, e.g. `[Array, Any]`)
   - `any typed+` (single leading `Any` + 1+ typed params, e.g. `[Any, String]`)
   - `any+` (all `Any`s, e.g. `[Any, Any]`)
 - Optional (`?`): Hashes every prefix from `optional_start..=args.len()` (e.g. `a b ? c d` ->
   `[a, b]`, `[a, b, c]`, `[a, b, c, d]`).
 - Variadic (`...`): Hashes non-variadic `[a, b, c]` (1 trailing arg) + variadic `[a, b, c, ...]`
   (2+ trailing args), plus any optional prefixes before `c`.
 - Fallback: Signatures with non-edge `Any`s (e.g. `[Any, typed, Any]`, `[Any, Any, typed]`)
    go into `fallback_methods` for linear matching after fast-path misses.

*/
