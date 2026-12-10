//! ccxiu's fixed exit codes.

mod exit_code;
mod exit_code_for;
#[cfg(test)]
mod exit_code_for_tests;
mod exit_code_number;
#[cfg(test)]
mod exit_code_number_tests;

pub use exit_code::ExitCode;
pub use exit_code_for::exit_code_for;
