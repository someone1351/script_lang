
#[derive(Debug, Default, Clone, Copy)]
pub struct MethodMeta {
    pub max_prefix_any: usize,
    pub max_postfix_any: usize,
    pub has_all_any: bool,
    pub has_typed_variadic: bool,
    pub has_any_variadic: bool,
}