use crate::inline_check_lookup::InlineCheckLookup;
use crate::parse::parse_inline_check;
use crate::parse::parse_lookup;
use crate::process::LiveRunner;
use crate::process::inline_check_with;
use crate::ting_error::TingError;
use std::path::Path;

pub fn inline_check(repo: &Path, id_or_name: &str) -> Result<InlineCheckLookup, TingError> {
    inline_check_with(&LiveRunner, repo, id_or_name, |text| parse_inline_check(text, parse_lookup))
}
