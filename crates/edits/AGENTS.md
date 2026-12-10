# edits: the zone guide

The edits crate plans one file's change and applies it. It has:
- `plan_string_edit`, for `edit-file`;
- `plan_symbol_edit`, for `edit`: it splices a symbol's on-disk span and checks it against `old_source`;
- `check_base_hash`, for `edit-file` and `write`;
- `read_current`, which reads a file's bytes;
- `plan_edit_file` and `plan_write`, which work out the change on those bytes, run Ting's parse check and write
  nothing, and return a `PlannedWrite` or a `FileRefusal`;
- `apply`, which writes a `PlannedWrite` whole through the files crate, then tells Ting and returns `Applied`;
- `TingClient`, what the planners and `apply` ask of Ting, and `LiveTing`, its implementation over the ting crate;
- `EditSymbolRequest` and `SymbolRefusal`, for `edit`;
- the `Answer` types the cli prints.

`plan_string_edit` and `plan_symbol_edit` do no I/O. The file reads and writes, the hashing and the line-ending work
are the files crate's; this crate calls them.

Every product file in `src/` holds one public symbol and has a sibling `<name>_tests.rs`.

The crate's rules are in `crates/edits/SPEC.md`. Its public API is in `crates/edits/INTERFACE.md`.

## Tests

Unit level: `ccjin run --level unit crates/edits`.

One test file: `make zone-test-one DIR=crates/edits CARGO_TEST_ARGS="-- <name>_tests::"`, for example
`plan_symbol_edit_tests::`.

Zone level: `ccjin run --level zone crates/edits`. `crates/edits/jin.toml` declares `edits-unit` and `edits-zone`;
`edits-zone` runs `tests/file_change`, which plans and applies on a real temporary folder with Ting's answers supplied by
a fake.
