use std::collections::HashMap;

use crate::{compiler::lir::error::{LirCompileError, LirCompileErrorType}, Loc};

pub struct LocManager {
    inds: HashMap<Loc, u32>,
    locs: Vec<Loc>,
}

impl LocManager {
    pub fn new() -> Self {
        Self {
            inds: HashMap::new(),
            locs: Vec::new(),
        }
    }

    pub fn get(&mut self, loc: &Loc) -> Result<u32, LirCompileError> {
        if let Some(&ind) = self.inds.get(loc) {
            return Ok(ind);
        }
        if self.locs.len() >= u32::MAX as usize {
            return Err(LirCompileError { loc: *loc, error_type: LirCompileErrorType::LocLimitReached });
        }
        let ind = self.locs.len() as u32;
        self.locs.push(*loc);
        self.inds.insert(*loc, ind);
        Ok(ind)
    }

    pub fn to_vec(self) -> Vec<Loc> {
        self.locs
    }
}
