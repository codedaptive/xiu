# edits: the zone guide

The edits crate plans one file's change and applies it. It has:
- `plan_string_edit`, for `edit-file`;
- `resolve_edit_symbol` and `plan_resolved_edit_symbol`, for `edit`: `resolve_edit_symbol` asks Ting (A1) for the symbol
  and returns a `ResolvedEdit`, whose `path()` is Ting's repo-relative file, without touching the disk, so a caller can
  check the file first; `plan_resolved_edit_symbol` then refuses a file outside the repository root or the walls before
  reading it, reads the file, and plans through `plan_symbol_edit`, which splices the symbol's on-disk span and checks it
  against `old_source`. A caller runs the two in turn, with walls or with none;
- `check_base_hash`, for `edit-file` and `write`;
- `plan_edit_file`, `plan_write` and `plan_resolved_edit_symbol`, which work out the change on the file's current bytes
  (`plan_edit_file` and `plan_write` on the bytes the caller read; `plan_resolved_edit_symbol` reads them with
  `files::read_current_at`), run Ting's parse check and write nothing, and return a `PlannedWrite` or a `FileRefusal`
  (`plan_resolved_edit_symbol`: an `EditSymbolRefusal`);
- `apply_within`, which writes a `PlannedWrite` whole through the files crate's walled writes, held to the repository
  root and the zone walls, then tells Ting and returns `Applied`;
- `TingClient`, what the planners and `apply_within` ask of Ting, and `LiveTing`, its implementation over the ting crate;
- `EditSymbolRequest`, `ResolvedEdit`, `SymbolRefusal`, `EditSymbolRefusal` and `Candidate`, for `edit`;
- `RefusalCause`, the kinds of refusal edits gives;
- `FileRefusal::new(outcome, reason)` and `EditSymbolRefusal::answer(outcome, reason, candidates)` build refusals;
  `FileRefusal::default()` is `Refused` with an empty reason; `From<FileRefusal>` turns a file refusal into an edit
  answer with no candidates. Callers build refusals through these, never as struct literals, and match with `..`;
- `FileEntry`, `Outcome` and `LinesChanged`, the parts of the answer the cli prints; a file entry's `eol` is files' `Eol`.

`plan_string_edit` and `plan_symbol_edit` do no I/O. The file reads and writes, the hashing and the line-ending work
are the files crate's; this crate calls them.

Every product file in `src/` holds one public symbol. A file that holds logic has a sibling `<name>_tests.rs`, except
`apply_within`, `resolve_edit_symbol`, `plan_resolved_edit_symbol` and `ResolvedEdit`'s `resolved_edit_new`,
`resolved_edit_path` and `resolved_edit_found` (covered by `tests/file_change` and `tests/edit_symbol`),
`pass_guard` (covered by the planners' tests) and the `TingClient` impl of `LiveTing`; files that only declare a type
or a trait, and `resolved_edit` (the struct alone), have none.
Test-only support files (`fake_ting*.rs`, each declared `#[cfg(test)]` in `lib.rs`) are not product files and have no
sibling `_tests.rs`.

The crate's rules are in [Zone promises: edits](../../docs/spec/SPEC-xiu-surface.md#zone-promises-edits).

## Tests

Unit level: `ccjin run --level unit crates/edits`.

One test file: `make zone-test-one DIR=crates/edits CARGO_TEST_ARGS="-- <name>_tests::"`, for example
`plan_symbol_edit_tests::`.

Zone level: `ccjin run --level zone crates/edits`. `crates/edits/jin.toml` declares `edits-unit` and `edits-zone`;
`edits-zone` runs `tests/file_change` and `tests/edit_symbol`, which plan and apply on a real temporary folder with
Ting's answers supplied by a fake.
