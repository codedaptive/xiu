// What C3 `inline-check` answers for the symbol it was given.
use crate::inline_check_answer::InlineCheckAnswer;
use crate::lookup::Lookup;

/// C3's answer: the symbol was looked up as for part B (`Checked`: answered, ambiguous or not found), or it is a
/// symbol Ting cannot inline, such as a struct (`Unsupported`, with Ting's `unsupported` text as `reason`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineCheckLookup {
    Checked(Lookup<InlineCheckAnswer>),
    Unsupported { id: String, reason: String },
}
