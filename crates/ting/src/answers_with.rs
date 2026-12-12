// Whether Ting answers a part, with the lookup and the help reader passed in so the rule is tested without a real
// ccting.
use crate::lists_part::lists_part;
use crate::part::Part;
use std::path::{Path, PathBuf};

/// Looks ccting up, and if found reads its `--help`; `lists_part` gives the answer.
pub(crate) fn answers_with(
    part: Part,
    lookup: impl FnOnce() -> Option<PathBuf>,
    help: impl FnOnce(&Path) -> Option<String>,
) -> bool {
    lookup().is_some_and(|ccting| lists_part(help(&ccting).as_deref(), part.commands()))
}
