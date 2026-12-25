//! Every item test is `#[ignore]`d, so a plain test run skips them; the root Makefile's `accept` runs them with
//! `--ignored --test-threads=1`. Each item runs the real built `ccxiu` in a scratch git repository it makes and
//! removes. With `ACCEPT_REPORT` set to a file path, each item appends one line `<id>: <title>: <verdict>` to it.
//!
//! The binary's path is read at compile time from `CARGO_BIN_EXE_ccxiu` with `option_env!`, so this target
//! still compiles when the package has no `ccxiu` binary target; every item then reports "not run" and fails.

mod support;

mod a1_edit_file_chain;
mod a2_stale_hash;
mod a3_line_endings;
mod a4_write_absent;
mod a5_dry_run;
mod a6_batch_all_or_nothing;
mod a7_batch_kill_recovery;
mod a8_undo;
mod a9_exit_codes;
mod a9_tokens_saved;
mod a10_edit_symbol;
mod a11_edit_parse_failure;
mod a12_edit_ambiguous;
mod a13_ting_after_edit;
mod a14_rename;
mod a15_rename_stale;
mod a16_rename_unverified;
mod a17_delete_reached;
mod a18_delete_cascade;
mod a19_move;
mod a20_move;
mod a21_inline;
mod a22_inline;
mod a23_inline;
mod a23_move;
mod a25_rename_walls;
mod a26_moot_aware;
mod parity_edit;
mod parity_rename;
mod parity_rename_go_refused;
mod parity_delete;
mod parity_delete_attributes;
mod parity_cascade;
mod parity_unsupported;
mod parity_batch;
mod parity_tsx;
mod parity_crlf;
mod parity_file_verbs;
mod gap_delete_rust;
mod gap_edit_python;
mod pyi_fixture;
