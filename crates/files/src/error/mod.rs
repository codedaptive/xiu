//! The crate's one error type, with its message and its underlying io error, and the "/" form its answers name
//! paths in.

mod files_error;
mod files_error_exists;
mod files_error_exists_folder;
#[cfg(test)]
mod files_error_exists_folder_tests;
#[cfg(test)]
mod files_error_exists_tests;
mod files_error_is_outside_root;
#[cfg(test)]
mod files_error_is_outside_root_tests;
mod files_error_refuse_folder;
#[cfg(test)]
mod files_error_refuse_folder_tests;
mod files_error_refused;
#[cfg(test)]
mod files_error_refused_tests;
mod files_error_source;
#[cfg(test)]
mod files_error_source_tests;
#[cfg(test)]
mod files_error_tests;
mod outside_root;
mod slash_path;
#[cfg(test)]
mod slash_path_tests;

pub use files_error::FilesError;
pub(crate) use outside_root::OUTSIDE_ROOT;
pub(crate) use slash_path::slash_path;
