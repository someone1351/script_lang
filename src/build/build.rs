use std::{path::{Path, PathBuf}, sync::Arc};

// use crate::script_lang::common::build;

use crate::{InstrPos, SymbolInd};

use super::{Instruction, Loc, };

// use super::super::primitive_types::*;

#[derive(Clone,Debug,Default)]
pub struct BuildFunc {
    // pub instruct_start_ind : usize,
    // pub instruct_end_ind : usize,
    // pub variadic : bool,
    // pub captures_num : usize,

    pub instruct_start_pos : InstrPos,
    pub instruct_len : InstrPos,
    pub params_num : u16,

    pub name_ind: Option<SymbolInd>, //Option<StringVal>,
}

pub type StringVal=Arc<str>;

// #[derive(Clone,Debug,Default)]
// pub struct Include {
//     pub path : PathBuf,
//     pub first_loc : Option<Loc>,
// }

#[derive(Default)]
pub struct Build {
    pub includes: Vec<(Arc<PathBuf>, Loc)>,
    pub symbols : Vec<StringVal>, //rc?
    pub instructions : Vec<Instruction>,
    pub functions : Vec<BuildFunc>,
    pub main_instruct_len : InstrPos,

    pub path:Option<PathBuf>,
    pub version:usize,
    pub src:Option<StringVal>,

    // pub instr_locs : HashMap<InstrPos,Loc>,
    pub locs:Vec<Loc>,

    // // pub include_first_locs : HashMap<usize,Loc>,

    // pub instr_locs_alt : Vec<(usize,Option<Loc>)>, //[(start_instr_pos,)]

    // pub instr_stack_var_names : HashMap<usize,usize>, //instr_ind, symbol_ind

    // // pub func_names : HashMap<usize,usize>, //func_ind, symbol_ind
    // // pub func_locs : HashMap<usize,Loc>, //func_ind, //can get from instr_locs[functions[i].instruct_start_pos]
}
impl std::fmt::Debug for Build {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        // write!(f, "Build({:?})", self.path.clone().unwrap_or(PathBuf::from("_")))
        write!(f, "Build({})", self.path.as_ref().and_then(|x|Some(x.to_string_lossy().to_string())).unwrap_or("_".to_string()))
    }
}
impl Build {
    pub fn path(&self) -> Option<&Path> {
        self.path.as_ref().map(|p|p.as_path())
    }

    pub fn include_path(&self, ind: usize) -> Option<&Arc<PathBuf>> {
        self.includes.get(ind).map(|(p, _)| p)
    }

    pub fn symbol(&self, ind: usize) -> Option<&StringVal> {
        self.symbols.get(ind)
    }

    fn format_instr(&self, instr: &Instruction) -> String {
        let sym = |ind: SymbolInd| -> String {
            self.symbols
                .get(ind as usize)
                .map(|s| format!("{:?} (#{ind})", s))
                .unwrap_or_else(|| format!("<missing_sym #{ind}>"))
        };

        match instr {
            Instruction::Include{ include_ind: ind, .. } => {
                let p = self
                    .includes
                    .get(*ind as usize)
                    .map(|(p, _)| format!("{p:?} (#{ind})"))
                    .unwrap_or_else(|| format!("<missing_include #{ind}>"));
                format!("Include({p})")
            }

            Instruction::ResultSymbol(ind) => format!("ResultSymbol({})", sym(*ind)),
            Instruction::GetConst { symbol_ind,allow_undefined,  .. } => {
                format!("GetConst {{ symbol: {}, allow_undefined: {allow_undefined} }}", sym(*symbol_ind))
            }
            // Instruction::CallMethod {
            //     symbol_ind,
            //     params_num,
            //     const_fallback,
            //     is_tail,
            //     is_try,
            //     ..

            // } => format!(
            //     "CallMethod {{ symbol: {}, params_num: {params_num}, const_fallback: {const_fallback}, is_tail: {is_tail}, is_try: {is_try} }}",
            //     sym(*symbol_ind)
            // ),
            Instruction::CallResult {
                params_num,
                call_name_ind,
                is_tail,
                // loc_ind,
                use_method,
                use_result,
                throw_error,
                pop_params,
                // is_try,
                ..



            } => {
                let name = call_name_ind
                    .map(sym)
                    .unwrap_or_else(|| "None".to_string());
                format!(
                    "CallResult {{ params_num: {params_num}, call_name: {name}, is_tail: {is_tail}, use_method:{use_method}, use_result:{use_result}, throw_error:{throw_error}, pop_params:{pop_params} }}"
                )
            }
            Instruction::ResolveMethod {
                symbol_ind,
                params_num,
                ..
            } => format!(
                "ResolveMethod {{ symbol: {}, params_num: {params_num} }}",
                sym(*symbol_ind)
            ),
            // Instruction::MethodError {
            //     symbol_ind,
            //     params_num,
            //     is_global_fallback,
            //     ..
            // } => format!(
            //     "MethodError {{ symbol: {}, params_num: {params_num}, is_global_fallback: {is_global_fallback} }}",
            //     sym(*symbol_ind)
            // ),
            Instruction::CopyResult { .. } => "CopyResult".to_string(),
            Instruction::CopyStackOffset {
                stack_offset,
                check_method,
                ..
            } => format!(
                "CopyStackOffset {{ stack_offset: {stack_offset}, check_method: {check_method} }}"
            ),

            other => format!("{other:?}"),
        }
    }

    pub fn print(&self) {
        println!(
            "Build ({:?})",
            self.path.as_deref().unwrap_or(Path::new("_"))
        );

        let main_end = self
            .functions
            .first()
            .map(|f| f.instruct_start_pos as usize)
            .unwrap_or(self.instructions.len());

        println!("    main instructions ({main_end}):");
        for (i, instruction) in self.instructions[0..main_end].iter().enumerate() {
            let loc_str = self
                .instr_loc(i)
                .map(|l| format!(" @ {l}"))
                .unwrap_or_default();
            println!("        {i}: {}{loc_str}", self.format_instr(instruction));
        }

        println!("    functions ({}):", self.functions.len());
        for (i, func) in self.functions.iter().enumerate() {
            let name = func
                .name_ind
                .and_then(|ind| self.symbol(ind as usize))
                .map(|n| &**n)
                // .as_deref()
                .unwrap_or("<anonymous>");
            let start = func.instruct_start_pos as usize;
            let end = start + func.instruct_len as usize;
            println!(
                "        {i} ({name}): params={}, range={start}..{end}",
                func.params_num
            );
            for (j, instruct) in self.instructions[start..end].iter().enumerate() {
                let abs_pos = start + j;
                let loc_str = self
                    .instr_loc(abs_pos)
                    .map(|l| format!(" @ {l}"))
                    .unwrap_or_default();
                println!(
                    "            {j} ({abs_pos}): {}{loc_str}",
                    self.format_instr(instruct)
                );
            }
        }
    }

    pub fn instr_loc(&self, instr_pos: usize) -> Option<Loc> {
        let loc_ind = match self.instructions.get(instr_pos)? {
            Instruction::Include { loc_ind, .. }
            | Instruction::Jmp { loc_ind, .. }
            // | Instruction::MakeStackVarRef { loc_ind, .. }
            // | Instruction::SetStackVarDeref { loc_ind, .. }
            // | Instruction::GetStackVarDeref { loc_ind, .. }

            | Instruction::MakeEnv { loc_ind, .. }
            | Instruction::SetEnvVar { loc_ind, .. }
            | Instruction::GetEnvVar { loc_ind, .. }
            | Instruction::PopEnv { loc_ind }

            | Instruction::SetStackVar { loc_ind, .. }
            | Instruction::GetStackVar { loc_ind, .. }
            | Instruction::StackPush { loc_ind }
            | Instruction::StackLocals { loc_ind, .. }
            | Instruction::StackPop { loc_ind, .. }
            | Instruction::StackSwap { loc_ind }
            | Instruction::StackRotRight { loc_ind }
            | Instruction::StackRotLeft { loc_ind }
            | Instruction::StackDup { loc_ind }
            | Instruction::GetConst { loc_ind, .. }
            // | Instruction::CallMethod { loc_ind, .. }
            | Instruction::CallResult { loc_ind, .. }

            // |Instruction::MethodError { loc_ind,.. }
            |Instruction::CopyResult { loc_ind }
            |Instruction::CopyStackOffset {loc_ind, .. }
            |Instruction::ResolveMethod { loc_ind, .. }

            => *loc_ind as usize,


            _ => return None,
        };
        self.locs.get(loc_ind).copied()
    }
}

