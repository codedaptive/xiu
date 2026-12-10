// What C3 `inline-check` answers for the symbol it was given.
use crate::inline_check_answer::InlineCheckAnswer;
use crate::lookup::Lookup;

/// C3's answer: the symbol was looked up as for part B (`Checked`: answered, ambiguous or not found), Ting's index
/// is stale (`Stale`), or Ting cannot inline it (`Unsupported`, with Ting's `unsupported` text as `reason`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineCheckLookup {
    Checked(Lookup<InlineCheckAnswer>),
    /// The symbol's file on disk changed since Ting indexed it, past Ting's time bound. Ting gives only the disk
    /// `hash` then, no verdict; the caller refuses to act on it.
    Stale { hash: String },
    /// `id` is the symbol's id for a symbol that is not a function or method, such as a struct; none for a symbol
    /// in a language Ting has no inline rules for (such as Go).
    Unsupported { id: Option<String>, reason: String },
}
