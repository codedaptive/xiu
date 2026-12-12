use std::path::Path;
use ting::{Lookup, OrphanedByAnswer, ReachableAnswer, ReferencesAnswer, TingError};

pub trait PartBTing {
    fn references(&self, repo: &Path, id: &str) -> Result<Lookup<ReferencesAnswer>, TingError>;
    fn reachable(&self, repo: &Path, id: &str) -> Result<Lookup<ReachableAnswer>, TingError>;
    fn orphaned_by(&self, repo: &Path, ids: &[&str]) -> Result<Lookup<OrphanedByAnswer>, TingError>;
}
