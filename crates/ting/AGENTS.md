# ting

`ting` is the only place Xiu talks to Code Chi Ting (`docs/spec/SPEC-ting-xiu.md`). It does three things:

- is `ccting` available: on PATH, and `ccting --version` exits 0;
- does Ting answer a part, A, B or C, of the spec: `ccting --help` exits 0 and its Commands table lists every command of the part;
- run part A's typed calls (`symbol`, `symbols_in`, `parse_check`, `changed`), part B's (`references`, `reachable`, `orphaned_by`) and part C's (`module_path`, `imports`, `inline_check`), returning typed answers or a `TingError`.

The part rule is in `src/client/lists_part.rs`, `src/client/listed_commands.rs` and `src/client/probe_args.rs`. The spec names no detection rule yet, so change only those files when it does.

`src/process/run_ccting.rs` runs each typed call for parts A, B and C and returns its text. It returns `NotAvailable` if `repo` is not an existing folder. The installed `ccting` takes `--path`, not `--repo`, and exits 1 for a usage error or a folder with no index at or above it. It answers from the nearest index at or above `--path`. `src/parse/check_index_root.rs` refuses an answer from another folder's index (`OutsideRepo`). On Windows it compares both paths in plain form.

`SymbolAnswer::NotIndexed { id, file, hash }` is an A1 answer for an id in a file Ting does not index. It is read from `not_indexed` set to `true` or a string (ccting 1.1.8 sends a string), and Ting's text is never kept.

One public symbol per file, each with a sibling `_tests.rs` where it has pure behaviour.

`crates/ting/CONDITIONS.md` lists the conditions and their tests.

`make zone-test-one DIR=crates/ting GROUP=unit` runs the unit tests. They are given Ting's answers and never run `ccting`.

`make zone-test-one DIR=crates/ting GROUP=integration` runs these six ZIT targets:

- `tests/availability.rs` runs the real lookup on a PATH holding one empty directory;
- `tests/part_a.rs` runs the real `ccting` in a throwaway repository it makes and removes;
- `tests/part_b.rs` does the same for part B's three calls;
- `tests/part_c.rs` does the same for part C's three calls;
- `tests/scratch_state_teardown.rs` proves the private-state teardown: a stop for a lone `builder.pid`, and, with a stand-in `ccting` first on PATH, that the stop reaches the throwaway folder and that a marker left behind keeps the folder and fails naming it (macOS, Linux and Windows);
- `tests/bounded_timeout.rs` proves the timeout path: a call bounded at 300 ms ends its worker with exit code 124 before its late work runs.

`tests/contract_live.rs` is a RIT marked `codechi:test rit`. It checks the whole contract against the installed `ccting` in a throwaway repository. It runs at landing and in the crate's `GROUP=integration` run.

`tests/support/repo.rs` (with `tests/support/repo/`) holds the shared `Repo` fixture: `Repo::with(prefix, files)` makes a throwaway repository and sets `TING_TEST_REPO` to its folder, `Repo::new()` is part C's, and dropping a `Repo` removes the variable after the teardown below returns. Each real-`ccting` test (`part_a`, `part_b`, `part_c`, `contract_live`) runs its body in a worker: `support::in_worker` (`tests/support/in_worker.rs`) re-runs the test binary on its exact test name as a held child, one at a time; an unsuccessful exit or missing completion marker fails the test with one line: `<test> worker exited with <status> (body finished: <true|false>); stderr: "<escaped>"; stdout: "<escaped>"`. `support::bounded` bounds each Ting call at `CALL_BOUND` (120 s); on timeout it prints `<call> did not answer within <bound>; exited without cleanup; kept state folder <CCTING_STATE_DIR or none>; kept repository folder <TING_TEST_REPO or none>` and exits with code 124 without cleanup, so the call's thread cannot outlive the worker. `support::run_held` runs a command as a held child with no pipes: it keeps the child's stdout and stderr in two temporary files, removed afterwards, kills the child at the bound and names the step that failed. `tests/support/init_repo.rs` runs `git init -q` and `ccting init -y` through it and returns an error naming the failed step, never panicking. `ScratchState::new` gives each real-`ccting` test an isolated home at `<CCTING_STATE_DIR>/home`: it points `HOME`, `USERPROFILE`, `APPDATA` and `LOCALAPPDATA` at it and `XDG_CONFIG_HOME`, `XDG_STATE_HOME`, `XDG_DATA_HOME` and `XDG_CACHE_HOME` at folders inside it, teardown restores them, and the home goes with the state folder. The tests never run `ccting uninit`. `tests/support/repo/drop.rs` first stops the private server through `ScratchState::finish` (`teardown_state_dir`); a marker left keeps the repository folder and fails naming it. Otherwise `tests/support/remove_scratch.rs` removes the repository folder only when it is the exact folder created, directly under the scratch root (`tests/support/scratch_root.rs`: `/tmp` on unix), a folder and not a symlink, with no live `.ccting/writer.pid` and, on unix, no open `.ccting` handle under `lsof +D`. Any failed check removes nothing, keeps the folder and fails naming it, or only prints the message when the thread is already panicking.

The private-`ccting` teardown is `src/process/teardown_state_dir.rs` (with `src/process/teardown_with.rs`, `src/process/retry_in_use.rs` and `TeardownReport`), compiled only with the `test-support` feature. When `server.pid` or `builder.pid` exists, it runs `ccting daemon --stop` with `CCTING_STATE_DIR` set on that command. A marker left afterwards keeps the folder; otherwise the folder is removed. On Windows the removal retries every 100 ms for up to 5 s while the OS reports the folder in use (errors 32 and 5), then reports the last error. It never kills a pid read from a file. The crate's own tests turn the feature on through a dev-dependency on the crate itself; `tests/support/scratch_state` calls it. `tests/scratch_removal.rs` (a ZIT) proves `remove_scratch`'s refusals and its removal.

The keep-and-fail test uses `ccting-stub`, a test-only binary (`[[bin]]` in `crates/ting/Cargo.toml`, built only with the `test-support` feature). The test copies it into a throwaway folder as `ccting` (`ccting.exe` on Windows) and puts that folder first on PATH. The stub writes its `CCTING_STATE_DIR` and arguments to `stop-reached` beside itself, exits 0, and the test removes the folder afterwards.

Jin is off. Build and test through `make zone-test-one`. The root `Cargo.lock` is Orc-Xiu's.
