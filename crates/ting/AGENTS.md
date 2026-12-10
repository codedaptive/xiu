# ting

`ting` is the only place Xiu talks to Code Chi Ting (`docs/spec/SPEC-ting-xiu.md`). It does three things:

- is `ccting` available: on PATH, and `ccting --version` exits 0;
- does Ting answer a part, A, B or C, of the spec: `ccting --help` exits 0 and its Commands table lists every command of the part;
- run part A's typed calls (`symbol`, `symbols_in`, `parse_check`, `changed`) and part B's (`references`, `reachable`, `orphaned_by`), returning typed answers or a `TingError`.

The availability rule is `src/decide.rs`. The part rule is `src/lists_part.rs`, `src/listed_commands.rs` and `src/probe_args.rs`. The spec names no detection rule yet, so change only those files when it does. `src/run_ccting.rs` runs one typed call and returns its text; every typed call of parts A and B, and part C when it comes, reuses it. The installed `ccting` takes `--path`, not `--repo`, and exits 1 for a usage error and for a folder with no index at or above it. It answers from the nearest index at or above `--path`, so `src/check_index_root.rs` refuses an answer from another folder's index (`OutsideRepo`), and `src/run_ccting.rs` returns `NotAvailable` for a `repo` that is not an existing folder.

One public symbol per file, each with a sibling `_tests.rs` where it has pure behaviour.

Unit tests (`jin check ting-unit`) are given Ting's answers: the lookup, the probe and the help reader are passed in, and no test runs `ccting`.

Three ZIT files run under `jin check ting-zone`:

- `tests/availability.rs` runs the real lookup on a PATH holding one empty directory;
- `tests/part_a.rs` runs the real `ccting` in a throwaway repository it makes and removes;
- `tests/part_b.rs` does the same for part B's three calls.

Build and test only through `make zone-test-one` or `ccjin`. The root `Cargo.lock` is Orc-Xiu's.
