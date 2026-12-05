use std::{collections::HashMap, path::PathBuf, sync::Arc};
use crate::{ast::error::AstCompileErrorType, IncludeInd, Loc};

pub struct IncludeManager {
    inds: HashMap<String, IncludeInd>,
    includes: Vec<(Arc<PathBuf>, Loc)>,
}

impl IncludeManager {
    pub fn new() -> Self {
        Self {
            inds: HashMap::new(),
            includes: Vec::new(),
        }
    }

    pub fn get(&mut self, symbol: &str, loc: Loc) -> Result<IncludeInd, AstCompileErrorType> {
        if let Some(&ind) = self.inds.get(symbol) {
            return Ok(ind);
        }
        if self.includes.len() >= IncludeInd::MAX as usize {
            return Err(AstCompileErrorType::LimitExceeded("include_paths"));
        }
        let ind = self.includes.len() as IncludeInd;
        self.includes.push((Arc::new(PathBuf::from(symbol)), loc));
        self.inds.insert(symbol.to_string(), ind);
        Ok(ind)
    }

    pub fn to_vec(self) -> Vec<(Arc<PathBuf>, Loc)> {
        self.includes
    }
}
