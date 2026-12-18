use crate::ccting_runner::CctingRunner;
use crate::inline_check_lookup::InlineCheckLookup;
use crate::parse_inline_check::parse_inline_check;
use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn inline_check_with(
    runner: &dyn CctingRunner,
    repo: &Path,
    id_or_name: &str,
) -> Result<InlineCheckLookup, TingError> {
    parse_inline_check(&runner.run(repo, "inline-check", &[id_or_name], None)?)
}
