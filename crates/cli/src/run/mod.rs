//! Running one ccxiu command line from start to exit code.

mod answer_call;
#[cfg(test)]
mod answer_call_tests;
mod render_answer;
#[cfg(test)]
mod render_answer_tests;
mod run_main;
mod settle_savings;
#[cfg(test)]
mod settle_savings_tests;

pub use answer_call::answer_call;
pub use render_answer::render_answer;
pub use run_main::run_main;
pub use settle_savings::settle_savings;
