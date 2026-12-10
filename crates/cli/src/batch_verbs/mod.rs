//! The batch verbs, `batch` and `undo`, and the recovery every call runs first, on the files crate's batch writer.

mod files_error_answer;
#[cfg(test)]
mod files_error_answer_tests;

pub use files_error_answer::files_error_answer;
