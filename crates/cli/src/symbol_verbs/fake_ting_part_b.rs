use super::{FakeTing, PartBTing};
use std::path::Path;
use ting::{Lookup, OrphanedByAnswer, ReachableAnswer, ReferencesAnswer, TingError};

impl PartBTing for FakeTing {
    fn references(&self, _repo: &Path, id: &str) -> Result<Lookup<ReferencesAnswer>, TingError> {
        self.references.get(id).cloned().unwrap_or(Err(TingError::NotAvailable))
    }

    fn reachable(&self, _repo: &Path, id: &str) -> Result<Lookup<ReachableAnswer>, TingError> {
        self.reachable.get(id).cloned().unwrap_or(Err(TingError::NotAvailable))
    }

    fn orphaned_by(&self, _repo: &Path, ids: &[&str]) -> Result<Lookup<OrphanedByAnswer>, TingError> {
        self.orphaned_by.get(&ids.iter().map(|s| s.to_string()).collect::<Vec<_>>()).cloned().unwrap_or(Err(TingError::NotAvailable))
    }
}
