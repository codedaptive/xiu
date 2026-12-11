//! Running one ccxiu command line from start to exit code.

mod answer_call;
mod call_paths;
#[cfg(test)]
mod call_paths_tests;
mod check_call;
#[cfg(test)]
mod check_call_tests;
mod checked_call;
mod kept_overlap;
mod kept_refusal;
#[cfg(test)]
mod kept_refusal_tests;
mod overlap_refusal;
mod render_answer;
#[cfg(test)]
mod render_answer_tests;
mod report_recovery;
#[cfg(test)]
mod report_recovery_tests;
mod run_main;
mod run_stats;
#[cfg(test)]
mod run_stats_tests;
mod settle_savings;
#[cfg(test)]
mod settle_savings_tests;

pub use answer_call::answer_call;
pub use call_paths::call_paths;
pub use check_call::check_call;
pub use checked_call::CheckedCall;
pub use kept_overlap::kept_overlap;
pub use kept_refusal::kept_refusal;
pub use overlap_refusal::overlap_refusal;
pub use render_answer::render_answer;
pub use report_recovery::report_recovery;
pub use run_main::run_main;
pub use run_stats::run_stats;
pub use settle_savings::settle_savings;
