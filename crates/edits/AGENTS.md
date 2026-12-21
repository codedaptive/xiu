# edits: the zone guide

The edits crate plans one file's change and applies it. The planners write nothing. They return a `PlannedWrite`
or a refusal (`FileRefusal` for `edit-file` and `write`, `EditSymbolRefusal` for `edit`).

- For `edit-file` and `write`, the caller supplies the current bytes to `plan_edit_file` or `plan_write`.
  `plan_edit_file` uses `plan_string_edit` to match and replace the old text.
- For `edit`, call `resolve_edit_symbol` first. It asks Ting for the symbol without reading the file or telling Ting
  of a change. The caller can check `ResolvedEdit::path()` before planning.
- `plan_resolved_edit_symbol_on(disk, ..)` reads the symbol's file through `files::read_within` on the `Disk` it
  is given. It refuses paths outside the repository root or the zone walls. A folder at the symbol's path gives
  `is a folder`; a dangling link gives `is a dangling symlink`. Both are `Refused` (exit 1) with cause `PathRefused`.
  The cli calls `plan_resolved_edit_symbol`, which runs the same planner on `files::RealDisk`.
- `plan_found_symbol` checks Ting's hash against the file's. `plan_symbol_edit` checks the span and matches it
  against `old_source` before replacing it. Neither `plan_symbol_edit` nor `plan_string_edit` does I/O.

`plan_found_symbol`, `plan_edit_file` and `plan_write` share `plan_skeleton`. It runs the hash guard
(`check_base_hash` and `pass_guard`), asks the planner for its draft, runs `parse_gate` and builds the `FileEntry`
and `PlannedWrite`. The files crate handles hashing and line endings.

`apply_within_on` writes the plan atomically through a `files::Disk`, within the root and walls, then tells Ting
and returns `Applied`. `apply_within` calls it with `files::RealDisk`.
`join_notes` joins the plan's note and the notification note in that order with `; ` between them.
The planners and `apply_within` use `TingClient`. `LiveTing` calls the ting crate.

## Refusals

`FileRefusal` and `EditSymbolRefusal::Answer` carry `cause: RefusalCause`. Use
`FileRefusal::caused(cause, outcome, reason)` or `EditSymbolRefusal::caused(cause, outcome, reason, candidates)`
when the cause is known. `From<FileRefusal>` keeps the cause, outcome and reason and gives the answer no candidates.

`FileRefusal::new(outcome, reason)` and `EditSymbolRefusal::answer(outcome, reason, candidates)` take the cause
from `cause_for_outcome`: `Stale` gives `StaleHash`, `Unavailable` gives `TingUnavailable` and every other outcome
gives `PathRefused`. `FileRefusal::default()` calls `new` with `Refused` and an empty reason.

The crate's rules are in [Zone promises: edits](../../docs/spec/SPEC-xiu-surface.md#zone-promises-edits).

## Tests

Unit level: `make zone-test-one DIR=crates/edits`. A request proves its changes with `ccjin prove --level zut`.

One test file: `make zone-test-one DIR=crates/edits CARGO_TEST_ARGS="-- <name>_tests::"`, for example
`plan_symbol_edit_tests::`.

Every test in `src/` is `zut`. Tests that need Ting use `ting::FakeTing` from the `ting` dev-dependency with
`test-support` enabled. `plan_resolved_edit_symbol_on_tests` runs the planner on `files::MemoryDisk`.

Files with logic have a sibling `<name>_tests.rs` except `plan_resolved_edit_symbol`, `resolved_edit_new`,
`resolved_edit_path`, `resolved_edit_found` and `live_ting_client`. The one-line wrapper `apply_within` needs
no sibling test. `apply_within_on` has `apply_within_on_tests.rs`. The module list and files that only declare
types or traits need no sibling test.

`crates/edits/jin.toml` declares `edits-unit` and `edits-zone`. `edits-zone` selects the two targets in `tests/`.
Only those tests are `rit`. They use real temporary folders and fake Ting answers. `tests/file_change.rs` holds
only `apply_create`, one write in a real temporary folder. `apply_within_on_tests` runs the apply rows on
`files::MemoryDisk`. `tests/edit_symbol.rs` holds only `edit_symbol_crlf_round_trip`.
