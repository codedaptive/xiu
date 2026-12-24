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
#[cfg(unix)]
mod edit_python;
#[cfg(unix)]
mod inline_python;
#[cfg(unix)]
mod delete_rust;
#[cfg(unix)]
mod delete_rust_run;
#[cfg(unix)]
mod delete_shared_line;
#[cfg(unix)]
mod delete_leading_comment;
#[cfg(unix)]
mod inline_invalid_utf8;
#[cfg(unix)]
mod rename_rust;
#[cfg(unix)]
mod rename_typescript;
#[cfg(unix)]
mod crlf_symbol;
#[cfg(unix)]
mod crlf_write;
#[cfg(unix)]
mod move_mixed_language;
#[cfg(unix)]
mod not_indexed;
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
#[path = "../accept/support/contained.rs"]
mod containment;
#[path = "../accept/support/report.rs"]
mod report;
#[path = "../accept/support/temp_path.rs"]
mod temp_path;
mod support;
#[path = "verbs.rs"]
mod surface_verbs;
