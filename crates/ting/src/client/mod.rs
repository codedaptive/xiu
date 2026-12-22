mod answers;
mod answers_with;
#[cfg(feature = "test-support")]
mod contract_repo;
#[cfg(feature = "test-support")]
mod fake_ting;
mod listed_commands;
mod lists_part;
mod live_ting;
mod part;
mod part_commands;
mod probe_args;
mod read_help;
mod ting;
#[cfg(feature = "test-support")]
mod ting_contract;

pub use self::{answers::answers, live_ting::LiveTing, part::Part, ting::Ting};
#[cfg(feature = "test-support")]
pub use self::{contract_repo::CONTRACT_REPO, fake_ting::FakeTing, ting_contract::ting_contract};
pub(crate) use self::{
    answers_with::answers_with, listed_commands::listed_commands, lists_part::lists_part,
    probe_args::probe_args, read_help::read_help,
};

#[cfg(test)]
mod answers_with_tests;
#[cfg(test)]
mod listed_commands_tests;
#[cfg(test)]
mod lists_part_tests;
#[cfg(test)]
mod part_commands_tests;
#[cfg(test)]
mod probe_args_tests;
#[cfg(all(test, feature = "test-support"))]
mod ting_contract_tests;
#[cfg(all(test, feature = "test-support"))]
mod fake_ting_tests;
