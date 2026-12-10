//! Reading the command line: the commands, their arguments and the shared flags.

mod check_batch_items;
#[cfg(test)]
mod check_batch_items_tests;
mod check_verb_args;
#[cfg(test)]
mod check_verb_args_tests;
mod command_line;
mod param;
mod param_kind;
mod read_command_line;
#[cfg(test)]
mod read_command_line_tests;
mod read_verb_args;
#[cfg(test)]
mod read_verb_args_tests;
mod resolve_settings;
#[cfg(test)]
mod resolve_settings_tests;
mod settings;
mod shared_flags;
mod usage_error;
mod verb;
mod verb_all;
#[cfg(test)]
mod verb_all_tests;
mod verb_built;
#[cfg(test)]
mod verb_built_tests;
mod verb_call;
mod verb_cli_name;
#[cfg(test)]
mod verb_cli_name_tests;
mod verb_from_cli_name;
#[cfg(test)]
mod verb_from_cli_name_tests;
mod verb_from_mcp_name;
#[cfg(test)]
mod verb_from_mcp_name_tests;
mod verb_mcp_name;
#[cfg(test)]
mod verb_mcp_name_tests;
mod verb_params;
#[cfg(test)]
mod verb_params_tests;
mod verb_ting_part;
#[cfg(test)]
mod verb_ting_part_tests;

pub use check_batch_items::check_batch_items;
pub use check_verb_args::check_verb_args;
pub use command_line::CommandLine;
pub use param::Param;
pub use param_kind::ParamKind;
pub use read_command_line::read_command_line;
pub use read_verb_args::read_verb_args;
pub use resolve_settings::resolve_settings;
pub use settings::Settings;
pub use shared_flags::SharedFlags;
pub use usage_error::UsageError;
pub use verb::Verb;
pub use verb_call::VerbCall;
