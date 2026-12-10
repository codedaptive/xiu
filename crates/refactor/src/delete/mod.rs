//! Delete's refusal decision and cascade driver, with Ting's B2 and B3 answers given as data.

mod caller;
mod caller_kind;
mod cascade_chain;
mod cascade_mode;
mod cascade_outcome;
mod decide_delete;
mod decision;
mod delete_cascade;
mod reach_answers;
mod reachability;

pub use caller::Caller;
pub use caller_kind::CallerKind;
pub use cascade_mode::CascadeMode;
pub use cascade_outcome::CascadeOutcome;
pub use decide_delete::decide_delete;
pub use decision::Decision;
pub use delete_cascade::delete_cascade;
pub use reach_answers::ReachAnswers;
pub use reachability::Reachability;

#[cfg(test)]
mod cascade_chain_tests;
#[cfg(test)]
mod decide_delete_tests;
#[cfg(test)]
mod delete_cascade_tests;
