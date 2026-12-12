use super::PartBTing;
use std::path::Path;
use ting::{Lookup, OrphanedByAnswer, ReachableAnswer, ReferencesAnswer, TingError};

impl PartBTing for edits::LiveTing {
    fn references(&self, repo: &Path, id: &str) -> Result<Lookup<ReferencesAnswer>, TingError> {
        ting::references(repo, id)
    }

    fn reachable(&self, repo: &Path, id: &str) -> Result<Lookup<ReachableAnswer>, TingError> {
        ting::reachable(repo, id)
    }

    fn orphaned_by(&self, repo: &Path, ids: &[&str]) -> Result<Lookup<OrphanedByAnswer>, TingError> {
        ting::orphaned_by(repo, ids)
    }
}
