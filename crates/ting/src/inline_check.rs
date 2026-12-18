use crate::inline_check_lookup::InlineCheckLookup;
use crate::live_runner::LiveRunner;
use crate::ting_error::TingError;
use crate::typed_calls_with::inline_check_with;
use std::path::Path;

pub fn inline_check(repo: &Path, id_or_name: &str) -> Result<InlineCheckLookup, TingError> {
    inline_check_with(&LiveRunner, repo, id_or_name)
}
