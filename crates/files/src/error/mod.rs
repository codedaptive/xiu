//! The crate's one error type, with its message and its underlying io error.

mod files_error;
mod files_error_source;
#[cfg(test)]
mod files_error_source_tests;
#[cfg(test)]
mod files_error_tests;

pub use files_error::FilesError;
