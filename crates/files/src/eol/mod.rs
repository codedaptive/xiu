//! Line endings: which one a text uses, and converting a text to one.

mod as_str;
mod detect_eol;
// Small-files rule 2: the file is named after its symbol, Eol, which is also this folder's name.
#[allow(clippy::module_inception)]
mod eol;
mod to_eol;
#[cfg(test)]
mod as_str_tests;
#[cfg(test)]
mod detect_eol_tests;
#[cfg(test)]
mod eol_tests;
#[cfg(test)]
mod to_eol_tests;

pub use detect_eol::detect_eol;
pub use eol::Eol;
pub use to_eol::to_eol;
