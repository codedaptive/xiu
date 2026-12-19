use crate::client::Part;
use crate::client::lists_part;
use std::path::{Path, PathBuf};

pub(crate) fn answers_with(
    part: Part,
    lookup: impl FnOnce() -> Option<PathBuf>,
    help: impl FnOnce(&Path) -> Option<String>,
) -> bool {
    lookup().is_some_and(|ccting| lists_part(help(&ccting).as_deref(), part.commands()))
}
