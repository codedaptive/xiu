use crate::lookup::Lookup;
use crate::orphaned_by_answer::OrphanedByAnswer;
use crate::parse::parse_lookup;
use crate::process::LiveRunner;
use crate::process::orphaned_by_with;
use crate::ting_error::TingError;
use std::path::Path;

pub fn orphaned_by(repo: &Path, ids: &[&str]) -> Result<Lookup<OrphanedByAnswer>, TingError> {
    orphaned_by_with(&LiveRunner, repo, ids, parse_lookup)
}
