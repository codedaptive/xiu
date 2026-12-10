//! The help, describe and version texts.

mod describe_line;
#[cfg(test)]
mod describe_line_tests;
mod help_text;
#[cfg(test)]
mod help_text_tests;
mod version_line;
#[cfg(test)]
mod version_line_tests;

pub use describe_line::describe_line;
pub use help_text::help_text;
pub use version_line::version_line;
