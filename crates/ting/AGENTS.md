# ting

`ting` is the only place Xiu talks to Code Chi Ting (`docs/spec/SPEC-ting-xiu.md`). It does three things:

- is `ccting` available: on PATH, and `ccting --version` exits 0;
- does Ting answer a part, A, B or C, of the spec: `ccting --help` exits 0 and its Commands table lists every command of the part;
- run part A's typed calls (`symbol`, `symbols_in`, `parse_check`, `changed`), part B's (`references`, `reachable`, `orphaned_by`) and part C's (`module_path`, `imports`, `inline_check`), returning typed answers or a `TingError`.

The availability rule is `src/decide.rs`. The part rule is `src/lists_part.rs`, `src/listed_commands.rs` and `src/probe_args.rs`. The spec names no detection rule yet, so change only those files when it does. `src/run_ccting.rs` runs one typed call and returns its text; every typed call of parts A, B and C reuses it. The installed `ccting` takes `--path`, not `--repo`, and exits 1 for a usage error and for a folder with no index at or above it. It answers from the nearest index at or above `--path`, so `src/check_index_root.rs` refuses an answer from another folder's index (`OutsideRepo`; on Windows it compares both paths in plain form), and `src/run_ccting.rs` returns `NotAvailable` for a `repo` that is not an existing folder.

One public symbol per file, each with a sibling `_tests.rs` where it has pure behaviour.

Unit tests (`jin check ting-unit`) are given Ting's answers: the lookup, the probe and the help reader are passed in, and no test runs `ccting`.

Six ZIT files run under `jin check ting-zone`:

- `tests/availability.rs` runs the real lookup on a PATH holding one empty directory;
- `tests/part_a.rs` runs the real `ccting` in a throwaway repository it makes and removes;
- `tests/part_b.rs` does the same for part B's three calls;
- `tests/part_c.rs` does the same for part C's three calls;
- `tests/scratch_state_teardown.rs` proves the private-state teardown: a stop for a lone `builder.pid`, and, with a stand-in `ccting` first on PATH, that the stop reaches the throwaway folder and that a marker left behind keeps the folder and fails naming it (macOS, Linux and Windows);
- `tests/bounded_timeout.rs` proves the timeout path: a call bounded at 300 ms ends its worker with exit code 124 before its late work runs.

`tests/contract_live.rs` is a RIT (marked `codechi:test rit`: it joins the client to the installed Ting). It runs the whole contract against the real `ccting` in a throwaway repository, in the repository's rit run at landing, not under `ting-zone`.

`tests/support/mod.rs` holds the shared `Repo` fixture: `Repo::with(prefix, files)` makes a throwaway repository and sets `TING_TEST_REPO` to its folder, `Repo::new()` is part C's, and dropping a `Repo` removes the variable after `remove_repo` returns. Each real-`ccting` test (`part_a`, `part_b`, `part_c`, `contract_live`) runs its body in a worker: `support::in_worker` (`tests/support/in_worker.rs`) re-runs the test binary on its exact test name as a held child, one at a time; an unsuccessful exit or missing completion marker fails the test with one line: `<test> worker exited with <status> (body finished: <true|false>); stderr: "<escaped>"; stdout: "<escaped>"`. `support::bounded` bounds each Ting call at `CALL_BOUND` (120 s); on timeout it prints `<call> did not answer within <bound>; exited without cleanup; kept state folder <CCTING_STATE_DIR or none>; kept repository folder <TING_TEST_REPO or none>` and exits with code 124 without cleanup, so the call's thread cannot outlive the worker. `support::run_held` runs a command as a held child with no pipes: it keeps the child's stdout and stderr in two temporary files, removed afterwards, kills the child at the bound and names the step that failed. `tests/support/init_repo.rs` runs `git init -q` and `ccting init -y` through it and returns an error naming the failed step, never panicking. `tests/support/remove_repo.rs` runs `ccting uninit -f` through it and then removes the folder; it returns nothing, and when either step fails it panics with both results, or only prints them when the thread is already panicking.

The private-`ccting` teardown is `src/process/teardown_state_dir.rs` (with `src/process/teardown_with.rs`, `src/process/retry_in_use.rs` and `TeardownReport`), compiled only with the `test-support` feature. When `server.pid` or `builder.pid` exists, it runs `ccting daemon --stop` with `CCTING_STATE_DIR` set on that command. A marker left afterwards keeps the folder; otherwise the folder is removed. On Windows the removal retries every 100 ms for up to 5 s while the OS reports the folder in use (errors 32 and 5), then reports the last error. It never kills a pid read from a file. The crate's own tests turn the feature on through a dev-dependency on the crate itself; `tests/support/scratch_state` calls it.

The keep-and-fail test uses `ccting-stub`, a test-only binary (`[[bin]]` in `crates/ting/Cargo.toml`, built only with the `test-support` feature). The test copies it into a throwaway folder as `ccting` (`ccting.exe` on Windows) and puts that folder first on PATH. The stub writes its `CCTING_STATE_DIR` and arguments to `stop-reached` beside itself, exits 0, and the test removes the folder afterwards.

Build and test only through `make zone-test-one` or `ccjin`. The root `Cargo.lock` is Orc-Xiu's.
