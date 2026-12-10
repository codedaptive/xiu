//! Code Chi Xiu command line: the ccxiu binary's library.
//!
//! Each module is a folder of one-symbol files; its `mod.rs` re-exports them and this file re-exports each module's
//! public symbols, so callers write `cli::Answer`, `cli::Verb` and so on.

mod answer;
mod args;
mod exit;
mod help;
mod mcp;
mod run;
mod savings;

pub use answer::{Answer, FileChange, Outcome};
pub use args::{CommandLine, Param, ParamKind, Settings, SharedFlags, UsageError, Verb, VerbCall};
pub use exit::ExitCode;
pub use savings::Savings;
