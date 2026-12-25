# cli: the zone guide

The cli zone: the binary `ccxiu`. It reads the command line, runs the command, and prints the answer as text or JSON
with a fixed exit code. It also serves `ccxiu serve --mcp`, counts and records the tokens-saved estimate, answers `ccxiu stats`, runs `batch` and `undo` on the files crate's batch writer, and recovers every pending batch before each command, stopping the command when a record cannot be recovered.

It depends on `files`, `edits`, `refactor`, `ting` and `serde_json`. The symbol commands (`edit`, `rename`, `move`,
`inline`, `delete`) run through the refactor crate and Ting. The rules are in `docs/spec/SPEC-xiu-surface.md`
and `docs/spec/CLI-SPEC-codechi.md`. See [Zone promises: cli](../../docs/spec/SPEC-xiu-surface.md#zone-promises-cli).

Every product file in `src/` holds one public symbol, and has a sibling `<name>_tests.rs` where it has pure behaviour.

## Modules

- `src/args`: the shared flags, the command and its arguments (`Verb`, `Param`), the environment (`Settings`).
- `src/answer`: the `Answer`, its `Outcome`, its text and JSON forms, and `files_error_answer`, the answer for a files-crate error.
- `src/exit`: `ExitCode` and the one mapping from outcome to exit code.
- `src/run`: `run_main`, which the binary calls: one command line in, one exit code out; `check_call` holds the usage checks and `report_recovery` puts the recovery on the answer.
- `src/kept`: `kept_overlap`, which finds a command's or batch item's path kept whole by a batch record, and `kept_refusal`, the refusal that names it.
- `src/file_verbs`: edit-file and write: the path check, then the edits crate's plan (with its parse check through Ting) and whole write, and the answer from them.
- `src/batch_verbs`: `batch` and `undo` on the files crate's batch writer, and the recovery before each command (it stops the command when a record cannot be recovered).
- `src/savings`: the tokens-saved count, the line switch, its config file, its log, and the `stats` sum.
- `src/mcp`: the `serve --mcp` loop and its tool list.
- `src/help`: the `--help`, `--describe` and `--version` text.

## Tests

- Unit tests are the sibling `*_tests.rs` files in `src/`. `ccjin` check `cli-unit`, level unit.
- `tests/surface` runs the built `ccxiu` in throwaway repositories it makes and removes. They are ZITs. `ccjin` check
  `cli-zone`, level zone, run by the coordinator.
- `tests/accept` is the acceptance drive for `docs/spec/ACCEPT-xiu.md`, items A1 to A23, A25 and A26, plus three
  groups of rows with no ACCEPT item, each run alone with `CARGO_TEST_ARGS='-- --ignored --test-threads=1 <filter>'`:
  - `parity_`: ids are `PARITY-<verb>-<language>[-<case>]`, except the TSX and CRLF groups, which lead with the
    group: `PARITY-tsx-<verb>` and `PARITY-crlf-<verb>-<language>`.
    - `parity_edit.rs`, `parity_rename.rs`, `parity_delete.rs`, `parity_delete_attributes.rs`: edit, rename and
      delete on Swift, TypeScript and Go.
    - `parity_rename_go_refused.rs`: a Go cross-package rename whose Ting answer is incomplete (`not-indexed`) is
      refused (exit 1, nothing written).
    - `parity_file_verbs.rs`: `edit-file` and `write` on Python, Swift, TypeScript and Go, with the real
      `ccting`. In the `-written` rows the change lands with no `reason`, so the parse check ran. In the
      `-refused` rows Xiu refuses syntax that would not parse (exit 1, nothing written), and the reason names
      the parser's line and column.
    - `parity_cascade.rs`: on Swift, TypeScript and Go, `delete --cascade apply` removes a chain in one file
      but keeps the shared callee. In the `-reached` rows, a caller in another file reaches the root, so Xiu
      refuses to delete it (exit 1, nothing written). Swift and Go list the name-only place in `unverified`;
      TypeScript names the import as a file-level use.
    - `parity_unsupported.rs`: move and inline are unavailable on Swift and TypeScript (exit 3,
      `not supported for <language> yet`). Files stay unchanged.
    - `parity_batch.rs`: a batch with a symbol edit in Python, Swift, TypeScript or Go writes both files or neither.
    - `parity_tsx.rs`: TSX (`tsx`) edit, delete and same-file rename with the real Ting.
    - `parity_crlf.rs`: rename and delete keep CRLF on every line.
  - `gap_`: Python symbol edit and Rust delete (`gap_edit_python.rs`, `gap_delete_rust.rs`).
  - `pyi_`: every verb on a `.pyi` file (`pyi_fixture.rs`). These assert that Ting does not index `.pyi`: by name the symbol is
    not found; by id every verb is unavailable and the next step is edit-file.

  Every test is `#[ignore]`d. `make accept` at the root runs them. Set `ACCEPT_REPORT` to prove a row ran: with no
  `ccting` on `PATH` a row reports "not run" and cargo still says ok.

The checks are declared in `crates/cli/jin.toml`. Build and test through `make zone-test-one` or `ccjin`.

## Traps

- The ZITs pin `PATH` to an empty folder, so no `ccting` is found. The rows that need a parse check put a fake `ccting`
  first on `PATH`. That is unix only (`tests/surface/support.rs`).
- In a scratch repository with no index, the installed `ccting` exits 1 on `parse-check`. The edits crate treats
  any such error as "the parse check was not run" and the write goes ahead (`edits::plan_edit_file`,
  `edits::plan_write`; the cli only passes the note on). The accept rows that need a parse check index the
  scratch repository first (`TingIndex::init`), so there the check runs.
- Any `match` on `ting::TingError` must handle `OutsideRepo`: it is refused (exit 1) and nothing is written.
- A request folder runs `crates/cli/tests/accept` whole 4 times; after that, filter the run to the items concerned.
- After a dependency change the first `ccjin` run can fail while cargo rewrites `Cargo.lock`. Save the lock lines, then
  run it again. The root `Cargo.lock` is Orc-Xiu's.
