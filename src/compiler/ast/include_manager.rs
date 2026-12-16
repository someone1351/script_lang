use std::{collections::HashMap, path::{Component, Path, PathBuf}, sync::Arc};
use crate::{ast::error::{AstCompileError, AstCompileErrorType}, IncludeInd, Loc};


pub fn normalize_rel_path(path: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    return None;
                }
            }
            Component::Normal(part) => out.push(part),
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    if out.as_os_str().is_empty() {
        return None;
    }
    Some(out)
}
pub struct IncludeManager {
    base_dir: Option<PathBuf>,
    inds: HashMap<PathBuf, IncludeInd>,
    includes: Vec<(Arc<PathBuf>, Loc)>,
}

impl IncludeManager {
    pub fn new(script_path: Option<&Path>) -> Self {
        let base_dir = script_path.and_then(|p| p.parent()).map(Path::to_path_buf);
        Self {
            base_dir,
            inds: HashMap::new(),
            includes: Vec::new(),
        }
    }

    pub fn get(&mut self, symbol: &str, loc: &Loc) -> Result<IncludeInd, AstCompileError> {
        let raw_path = Path::new(symbol);
        let joined = match &self.base_dir {
            Some(dir) => dir.join(raw_path),
            None => raw_path.to_path_buf(),
        };

        let resolved = normalize_rel_path(&joined)
            .ok_or_else(|| AstCompileError { loc: *loc, error_type: AstCompileErrorType::InvalidIncludePath(symbol.to_string()) })?;

        if let Some(&ind) = self.inds.get(&resolved) {
            return Ok(ind);
        }

        if self.includes.len() >= IncludeInd::MAX as usize {
            return Err(AstCompileError { loc: *loc, error_type: AstCompileErrorType::LimitExceeded("include_paths") });
        }

        let ind = self.includes.len() as IncludeInd;
        self.includes.push((Arc::new(resolved.clone()), *loc));
        self.inds.insert(resolved, ind);
        Ok(ind)
    }

    pub fn to_vec(self) -> Vec<(Arc<PathBuf>, Loc)> {
        self.includes
    }
}