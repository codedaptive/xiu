use crate::live_runner::LiveRunner;
use crate::lookup::Lookup;
use crate::reachable_answer::ReachableAnswer;
use crate::ting_error::TingError;
use crate::typed_calls_with::reachable_with;
use std::path::Path;

pub fn reachable(repo: &Path, id_or_name: &str) -> Result<Lookup<ReachableAnswer>, TingError> {
    reachable_with(&LiveRunner, repo, id_or_name)
}
