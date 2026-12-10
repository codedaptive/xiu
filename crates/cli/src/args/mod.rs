//! Reading the command line: the commands, their arguments and the shared flags.

mod command_line;
mod param;
mod param_kind;
mod settings;
mod shared_flags;
mod usage_error;
mod verb;
mod verb_built;
#[cfg(test)]
mod verb_built_tests;
mod verb_call;
mod verb_names;
#[cfg(test)]
mod verb_names_tests;
mod verb_params;
#[cfg(test)]
mod verb_params_tests;

pub use command_line::CommandLine;
pub use param::Param;
pub use param_kind::ParamKind;
pub use settings::Settings;
pub use shared_flags::SharedFlags;
pub use usage_error::UsageError;
pub use verb::Verb;
pub use verb_call::VerbCall;
