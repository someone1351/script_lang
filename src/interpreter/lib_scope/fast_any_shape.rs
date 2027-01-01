
//google says so (all below)

use crate::interpreter::lib_scope::arg::Arg;


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FastAnyShape {
    TypedOnly,
    TrailingAny(usize),
    LeadingSingleAny,
    AllAny,
}

pub fn classify_fast_any_shape(slice: &[Arg]) -> Option<FastAnyShape> {
    if slice.is_empty() {
        return Some(FastAnyShape::TypedOnly);
    }

    let any_count = slice.iter().filter(|a| matches!(a, Arg::Any| Arg::AnyRef )).count();

    if any_count == 0 {
        return Some(FastAnyShape::TypedOnly);
    }
    if any_count == slice.len() {
        return Some(FastAnyShape::AllAny);
    }

    // Single leading Any followed only by typed args: [Any, typed+]
    if matches!(slice[0], Arg::Any| Arg::AnyRef ) && any_count == 1 && slice.len() >= 2 {
        return Some(FastAnyShape::LeadingSingleAny);
    }

    // Trailing Any(s) preceded only by typed args: [typed+, Any+]
    let trailing_any = slice
        .iter()
        .rev()
        .take_while(|a| matches!(a, Arg::Any))
        .count();
    if trailing_any > 0 && trailing_any == any_count {
        return Some(FastAnyShape::TrailingAny(trailing_any));
    }

    None
}