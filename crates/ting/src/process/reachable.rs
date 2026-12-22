use crate::lookup::Lookup;
use crate::parse::parse_lookup;
use crate::process::LiveRunner;
use crate::process::reachable_with;
use crate::reachable_answer::ReachableAnswer;
use crate::ting_error::TingError;
use std::path::Path;

pub fn reachable(repo: &Path, id_or_name: &str) -> Result<Lookup<ReachableAnswer>, TingError> {
    reachable_with(&LiveRunner, repo, id_or_name, parse_lookup)
}
