//! The tokens-saved line and its log.
//!
//! Every decision is a pure function; `count_savings` is the file-system glue that reads the config and the log,
//! reads the credited files and appends the log line, with `read_savings_config` and `append_savings_log`.

mod append_savings_log;
mod count_savings;
mod credit_files;
#[cfg(test)]
mod credit_files_tests;
mod plain_session;
#[cfg(test)]
mod plain_session_tests;
mod read_savings_config;
// The file is named after its one public symbol, the type that shares the module's name.
#[allow(clippy::module_inception)]
mod savings;
mod savings_config;
mod savings_line;
#[cfg(test)]
mod savings_line_tests;
mod savings_log_line;
#[cfg(test)]
mod savings_log_line_tests;
mod savings_numbers;
#[cfg(test)]
mod savings_numbers_tests;
mod savings_paths;
#[cfg(test)]
mod savings_paths_tests;
mod savings_switch;
#[cfg(test)]
mod savings_switch_tests;
mod seen_files;
#[cfg(test)]
mod seen_files_tests;
mod tokens_of;
#[cfg(test)]
mod tokens_of_tests;
mod utc_timestamp;
#[cfg(test)]
mod utc_timestamp_tests;

pub use count_savings::count_savings;
pub use credit_files::credit_files;
pub use plain_session::plain_session;
pub use savings::Savings;
pub use savings_config::SavingsConfig;
pub use savings_line::savings_line;
pub use savings_log_line::savings_log_line;
pub use savings_numbers::savings_numbers;
pub use savings_paths::savings_paths;
pub use savings_switch::savings_switch;
pub use seen_files::seen_files;
pub use tokens_of::tokens_of;
pub use utc_timestamp::utc_timestamp;
