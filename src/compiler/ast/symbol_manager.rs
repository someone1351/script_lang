use std::collections::HashMap;

use crate::{ast::error::{AstCompileError, AstCompileErrorType}, Loc, StringVal};

// use super::super::super::common::*;
// use crate::primitive_data::{IntVal,FloatVal};

// pub struct SymbolManager {

//     // inds : HashMap::<String,usize>,
//     inds : HashMap::<String,(StringVal,Option<usize>)>,
//     // inds : HashMap::<String,StringVal>,
//     methods : Vec<StringVal>,
// }

// impl SymbolManager {
//     pub fn new() -> Self {
//         Self {
//             inds:HashMap::new(),
//             methods:Vec::new(),
//         }
//     }
//     // pub fn get(&mut self, symbol : &str) -> usize {
//     //     let num = self.inds.len();
//     //     *self.inds.entry(symbol.to_string()).or_insert(num)
//     // }
//     pub fn get(&mut self, symbol : &str) -> StringVal {
//         self.inds.entry(symbol.to_string()).or_insert_with(||(StringVal::new(symbol),None)).clone().0.clone()
//     }
//     pub fn get_method(&mut self, symbol : &str) -> (StringVal,usize) {
//         let vals_len=self.methods.len();

//         let (val,method_ind)=self.inds.entry(symbol.to_string())
//             .and_modify(|x|{x.1=x.1.or(Some(vals_len));})
//             .or_insert_with(||(StringVal::new(symbol),Some(vals_len))).clone();

//         if method_ind.unwrap()==vals_len {
//             self.methods.push(StringVal::new(symbol));
//         }

//         (val,method_ind.unwrap())
//     }
//     pub fn to_vec(&self) -> Vec<StringVal> {
//         // let mut symbols = Vec::<String>::new();
//         // symbols.resize(self.inds.len(), String::new());

//         // for (s,&i) in self.inds.iter() {
//         //     *symbols.get_mut(i).unwrap()=s.clone();
//         // }

//         // symbols.iter().map(|x|StringT::new(x.clone())).collect::<_>()

//         self.methods.clone()
//     }
// }


//google says so

pub struct SymbolManager {
    inds: HashMap<String, u16>,
    symbols: Vec<StringVal>,
}

impl SymbolManager {
    pub fn new() -> Self {
        Self {
            inds: HashMap::new(),
            symbols: Vec::new(),
        }
    }

    pub fn get(&mut self, symbol: &str,loc:&Loc) -> Result<u16, AstCompileError> {
        if let Some(&ind) = self.inds.get(symbol) {
            return Ok(ind);
        }
        if self.symbols.len() >= u16::MAX as usize {
            return Err(AstCompileError{loc:*loc,error_type:AstCompileErrorType::SymbolLimitReached});
        }
        let ind = self.symbols.len() as u16;
        self.symbols.push(StringVal::new(symbol));
        self.inds.insert(symbol.to_string(), ind);
        Ok(ind)
    }

    pub fn to_vec(self) -> Vec<StringVal> {
        self.symbols
    }
}
