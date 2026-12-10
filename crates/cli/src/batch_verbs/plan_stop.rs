use crate::answer::Answer;
use crate::args::UsageError;

/// Why a batch stopped before the files crate was called: an answer to give (refused, stale, unavailable or
/// failed; exit 1, 4, 3 or 5), or a usage error (exit 2). The answer is boxed to keep the error small.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanStop {
    Answer(Box<Answer>),
    Usage(UsageError),
}
