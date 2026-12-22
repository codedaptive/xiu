mod classify_line;
mod closes_unopened;
mod line_code;
mod line_kind;

pub(crate) use classify_line::classify_line;
pub(crate) use closes_unopened::closes_unopened;
use line_code::line_code;
pub(crate) use line_kind::LineKind;

#[cfg(test)]
mod classify_line_tests;
#[cfg(test)]
mod closes_unopened_tests;
#[cfg(test)]
mod line_code_tests;
