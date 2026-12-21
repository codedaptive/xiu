use crate::lookup::Lookup;
use crate::parse::parse_lookup;
use crate::process::LiveRunner;
use crate::process::references_with;
use crate::references_answer::ReferencesAnswer;
use crate::ting_error::TingError;
use std::path::Path;

pub fn references(repo: &Path, id_or_name: &str) -> Result<Lookup<ReferencesAnswer>, TingError> {
    references_with(&LiveRunner, repo, id_or_name, parse_lookup)
}
