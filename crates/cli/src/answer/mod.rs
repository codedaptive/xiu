//! The answer every command gives: its outcome, the files it changed and the next step.

// The file is named after its one type, as every file here is; the type shares the module's name.
#[allow(clippy::module_inception)]
mod answer;
mod answer_ok;
#[cfg(test)]
mod answer_ok_tests;
mod file_change;
mod outcome;
mod outcome_name;
#[cfg(test)]
mod outcome_name_tests;

pub use answer::Answer;
pub use file_change::FileChange;
pub use outcome::Outcome;
