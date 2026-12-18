use crate::live_runner::LiveRunner;
use crate::lookup::Lookup;
use crate::references_answer::ReferencesAnswer;
use crate::ting_error::TingError;
use crate::typed_calls_with::references_with;
use std::path::Path;

pub fn references(repo: &Path, id_or_name: &str) -> Result<Lookup<ReferencesAnswer>, TingError> {
    references_with(&LiveRunner, repo, id_or_name)
}
