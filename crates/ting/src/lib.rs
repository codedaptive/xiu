//! The client for docs/spec/SPEC-ting-xiu.md, the only place Xiu talks to Ting (Code Chi Ting, the `ccting`
//! program). It answers whether Ting is available and whether it answers a part of that spec, so the cli can
//! refuse a command that needs Ting with exit 3.

mod answers;
mod answers_with;
mod available_with;
mod candidate_names;
mod classify_exit;
mod decide;
mod find_on_path;
mod is_available;
mod locate_ccting;
mod part;
mod part_commands;
mod probe_args;
mod probe_exit;
mod run_probe;

pub use answers::answers;
pub use is_available::is_available;
pub use part::Part;

#[cfg(test)]
mod answers_with_tests;
#[cfg(test)]
mod available_with_tests;
#[cfg(test)]
mod candidate_names_tests;
#[cfg(test)]
mod classify_exit_tests;
#[cfg(test)]
mod decide_tests;
#[cfg(test)]
mod find_on_path_tests;
#[cfg(test)]
mod part_commands_tests;
#[cfg(test)]
mod probe_args_tests;
