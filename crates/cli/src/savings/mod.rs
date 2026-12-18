//! The tokens-saved line, its log, and the `stats` sums over that log.
//!
//! Every decision is a pure function; `count_savings` is the file-system glue that reads the config and the log
//! and appends the log line, with `read_savings_config` and `append_savings_log`, and `read_savings_stats` is the
//! glue that reads the log for `stats`.

mod append_savings_log;
mod count_savings;
mod credit_files;
#[cfg(test)]
mod credit_files_tests;
mod days_from_civil;
#[cfg(test)]
mod days_from_civil_tests;
mod line_switched_on;
#[cfg(test)]
mod line_switched_on_tests;
mod parse_since;
#[cfg(test)]
mod parse_since_tests;
mod plain_session;
#[cfg(test)]
mod plain_session_tests;
mod read_savings_config;
mod read_savings_stats;
mod repo_stats;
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
mod stats_json;
#[cfg(test)]
mod stats_json_tests;
mod stats_sum;
#[cfg(test)]
mod stats_sum_tests;
mod stats_text;
#[cfg(test)]
mod stats_text_tests;
mod tokens_of;
#[cfg(test)]
mod tokens_of_tests;
mod utc_timestamp;
#[cfg(test)]
mod utc_timestamp_tests;
mod with_commas;
#[cfg(test)]
mod with_commas_tests;

pub use count_savings::count_savings;
pub use credit_files::credit_files;
pub use days_from_civil::days_from_civil;
pub use line_switched_on::line_switched_on;
pub use parse_since::parse_since;
pub use plain_session::plain_session;
pub(crate) use read_savings_config::read_savings_config;
pub use read_savings_stats::read_savings_stats;
pub use repo_stats::RepoStats;
pub use savings::Savings;
pub use savings_config::SavingsConfig;
pub use savings_line::savings_line;
pub use savings_log_line::savings_log_line;
pub use savings_numbers::savings_numbers;
pub use savings_paths::savings_paths;
pub use savings_switch::savings_switch;
pub use seen_files::seen_files;
pub use stats_json::stats_json;
pub use stats_sum::stats_sum;
pub use stats_text::stats_text;
pub use tokens_of::tokens_of;
pub use utc_timestamp::utc_timestamp;
