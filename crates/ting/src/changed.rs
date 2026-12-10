// A4 `changed`: tells Ting which files changed on disk.
use crate::changed_answer::ChangedAnswer;
use crate::parse_answer::parse_answer;
use crate::run_ccting::run_ccting;
use crate::ting_error::TingError;
use std::path::Path;

/// A4: tells Ting that `paths` (relative to `repo`) changed on disk; it re-reads them before its next answer
/// about them. Answers which paths Ting accepted and which it refused.
pub fn changed(repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError> {
    parse_answer(&run_ccting(repo, "changed", paths, None)?)
}
