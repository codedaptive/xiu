//! The answer every command gives: its outcome, the files it changed and the next step.

// The file is named after its one type, as every file here is; the type shares the module's name.
#[allow(clippy::module_inception)]
mod answer;
mod answer_json;
#[cfg(test)]
mod answer_json_tests;
mod answer_ok;
#[cfg(test)]
mod answer_ok_tests;
mod answer_text;
#[cfg(test)]
mod answer_text_tests;
mod file_change;
mod outcome;
mod outcome_name;
#[cfg(test)]
mod outcome_name_tests;
mod recovered;
mod ting_unavailable;
#[cfg(test)]
mod ting_unavailable_tests;

pub use answer::Answer;
pub use answer_json::answer_json;
pub use answer_text::answer_text;
pub use file_change::FileChange;
pub use outcome::Outcome;
pub use recovered::Recovered;
pub use ting_unavailable::ting_unavailable;
