// C3 `inline-check`: whether a function can be inlined at its call sites.
use crate::inline_check_lookup::InlineCheckLookup;
use crate::parse_inline_check::parse_inline_check;
use crate::run_ccting::run_ccting;
use crate::ting_error::TingError;
use std::path::Path;

/// C3: whether the function `id_or_name` in `repo` can be inlined, with its body and parameters or the reason it
/// cannot, its call sites and each file's hash; the candidates or not found as for part B; stale, with only the
/// disk hash, when Ting's index is behind the disk; unsupported for a symbol that is not a function or method, or
/// one in a language Ting has no inline rules for.
pub fn inline_check(repo: &Path, id_or_name: &str) -> Result<InlineCheckLookup, TingError> {
    parse_inline_check(&run_ccting(repo, "inline-check", &[id_or_name], None)?)
}
