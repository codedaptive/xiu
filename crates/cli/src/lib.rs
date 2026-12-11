//! Code Chi Xiu command line: the ccxiu binary's library.
//!
//! Each module is a folder of one-symbol files; its `mod.rs` re-exports them and this file re-exports each module's
//! public symbols, so callers write `cli::Answer`, `cli::Verb` and so on.

mod answer;
mod args;
mod batch_verbs;
mod exit;
mod file_verbs;
mod help;
mod kept;
mod mcp;
mod run;
mod savings;

pub use answer::*;
pub use args::*;
pub use batch_verbs::*;
pub use exit::*;
pub use file_verbs::*;
pub use help::*;
pub use kept::*;
pub use mcp::*;
pub use run::*;
pub use savings::*;
