use std::{fmt::Debug, path::Path};

use crate::{lir::{error::LirCompileError, Lir}, builder::{Builder, BuilderError}, BuildT, Loc, StringVal};

//google says so

#[derive(Debug, Clone)]
pub enum FuncCompileError<E: Clone + Debug> {
    Builder(BuilderError<E>),
    LirVar(LirCompileError),
}

//google says so
pub fn compile_func_builder<'a, 'p, T, E, P, F>(
    // name: Option<&'a str>,
    params: P,
    variadic: bool,
    version: usize,
    path: Option<&'p Path>,
    src: Option<StringVal>,
    build_fn: F,
    mut eval_cb: impl FnMut(&mut Builder<'a, T, E>, T) -> Result<(), BuilderError<E>> + 'a,
) -> Result<BuildT, FuncCompileError<E>>
where
    T: Clone + 'a,
    E: Clone + Debug + 'a,
    P: IntoIterator<Item = &'a str>,
    F: FnOnce(&mut Builder<'a, T, E>),
{
    let mut builder = Builder::new();
    builder.func_start(params, variadic, None,Loc::zero());
    build_fn(&mut builder);
    builder.func_end(Loc::zero()); //.end_stack_check();

    let mut lir = Lir::new(); //true
    builder
        .generate_lir(&mut lir, move|b, p| eval_cb(b, p))
        .map_err(FuncCompileError::Builder)?;
    // lir.calc_vars() //false
    //     .map_err(FuncCompileError::LirVar)?;
    // lir.calc_labels_gotos().map_err(FuncCompileError::LirVar)?;
    // lir.mark_tail_calls();

    let build = lir.compile(version, path, src, ).map_err(FuncCompileError::LirVar)?;
    Ok(BuildT::new(build))
}


//google says so
pub fn compile_func<'a, P, F>(
    // name: Option<&'a str>,
    params: P,
    variadic: bool,
    build_fn: F,
) -> Result<BuildT, FuncCompileError<()>>
where
    P: IntoIterator<Item = &'a str>,
    F: FnOnce(&mut Builder<'a, (), ()>),
{
    compile_func_builder(params, variadic, 0, None, None, build_fn, |_, _| Ok(()))
}
