// codechi:test zit
mod batch;
mod commit_planned;
#[cfg(unix)]
mod edit;
#[cfg(unix)]
mod rename;
#[cfg(unix)]
#[path = "move.rs"]
mod move_tests;
#[cfg(unix)]
mod delete;
#[cfg(unix)]
mod inline;
mod kept_records;
mod layer_check;
mod missing_hash;
#[path = "file_verbs.rs"]
mod surface_file_verbs;
#[path = "mcp.rs"]
mod surface_mcp;
#[path = "shared_flags.rs"]
mod surface_shared_flags;
mod run_main;
mod savings;
#[path = "../accept/support/sha256.rs"]
mod sha256;
mod support;
#[path = "verbs.rs"]
mod surface_verbs;
