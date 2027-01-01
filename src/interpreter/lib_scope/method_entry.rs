
//google says so (all below)

use crate::{interpreter::lib_scope::{arg::Arg, MethodType}, CoreType, ParamSlice, StringVal,  };

// 4. Stored entry inside each hash bucket (and inside fallback Vecs)
#[derive(Clone)]
pub struct MethodEntry<C: CoreType> {
    pub name:StringVal,
    pub method_type: MethodType<C>,
    pub args_path: Vec<Arg>,
    pub custom_mut_ref_inds: Vec<usize>,
    pub custom_ref_inds: Vec<usize>,
    pub variadic_is_mut_ref: bool,
    pub variadic: bool,
}

// === Helper methods on MethodEntry ===

impl<C: CoreType> MethodEntry<C> {
    pub fn from_args_slice(
        slice: &[Arg],
        method_type: MethodType<C>,
        variadic: bool,
        name:StringVal,
    ) -> Self {
        let mut custom_mut_ref_inds = Vec::new();
        let mut custom_ref_inds = Vec::new();

        for (i, &arg) in slice.iter().enumerate() {
            match arg {
                Arg::CustomMutRef(_) => custom_mut_ref_inds.push(i),
                Arg::CustomRef(_) => custom_ref_inds.push(i),
                _ => {}
            }
        }

        let variadic_is_mut_ref =
            variadic && matches!(slice.last(), Some(Arg::CustomMutRef(_)));

        Self {
            method_type,
            args_path: slice.to_vec(),
            custom_mut_ref_inds,
            custom_ref_inds,
            variadic_is_mut_ref,
            variadic,
            name,
        }
    }

    pub(super) fn matches_mutability(&self, params: ParamSlice<'_>) -> bool {
        if !self
            .custom_mut_ref_inds
            .iter()
            .all(|&i| params.get(i).is_mut())
        {
            return false;
        }

        if self.variadic_is_mut_ref {
            let var_start = self.args_path.len() - 1;
            for i in var_start..params.len() {
                if !params.get(i).is_mut() {
                    return false;
                }
            }
        }

        true
    }

    pub(super) fn matches_fallback(&self, params: ParamSlice<'_>) -> bool {
        let req_len = self.args_path.len();

        if self.variadic {
            if params.len() < req_len {
                return false;
            }
            for i in 0..(req_len - 1) {
                if !self.args_path[i].is_value(params.get(i)) {
                    return false;
                }
            }
            let var_arg = self.args_path[req_len - 1];
            for i in (req_len - 1)..params.len() {
                if !var_arg.is_value(params.get(i)) {
                    return false;
                }
            }
            true
        } else {
            if params.len() != req_len {
                return false;
            }
            for i in 0..req_len {
                if !self.args_path[i].is_value(params.get(i)) {
                    return false;
                }
            }
            true
        }
    }


    fn sort_bucket(bucket: &mut Vec<Self>) {
        bucket.sort_by(|a, b| {
            // Higher typed-arg count first (useful for fallback_methods),
            // then most custom_mut_refs, then most custom_refs, then non-variadic first.
            let a_typed = a.args_path.iter().filter(|x| !matches!(x, Arg::Any| Arg::AnyRef )).count();
            let b_typed = b.args_path.iter().filter(|x| !matches!(x, Arg::Any| Arg::AnyRef )).count();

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

    pub fn upsert_into_bucket(bucket: &mut Vec<Self>, entry: Self) {
        if let Some(existing) = bucket
            .iter_mut()
            .find(|e| e.args_path == entry.args_path && e.variadic == entry.variadic)
        {
            *existing = entry;
        } else {
            bucket.push(entry);
        }
        Self::sort_bucket(bucket);
    }
}
