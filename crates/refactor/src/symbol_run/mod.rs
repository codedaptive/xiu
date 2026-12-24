mod block_end;
mod classify_line;
mod decorator_line;
mod closes_unopened;
mod line_code;
mod line_kind;
mod odd_count;
mod run_range;
mod typescript_block_end;

pub(crate) use block_end::BlockEnd;
use decorator_line::decorator_line;
use typescript_block_end::typescript_block_end;

pub(crate) use classify_line::classify_line;
pub(crate) use closes_unopened::closes_unopened;
use line_code::line_code;
pub(crate) use line_kind::LineKind;
pub(crate) use odd_count::odd_count;
pub(crate) use run_range::run_range;

#[cfg(test)]
mod classify_line_tests;
#[cfg(test)]
mod closes_unopened_tests;
#[cfg(test)]
mod decorator_line_tests;
#[cfg(test)]
mod line_code_tests;
#[cfg(test)]
mod odd_count_tests;
#[cfg(test)]
mod run_range_tests;
#[cfg(test)]
mod typescript_block_end_tests;
