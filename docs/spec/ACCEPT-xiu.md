# Acceptance: Code Chi Xiu

`make accept` runs every item below on this Mac, plus the Windows run on gammaAI (`make windows-run`). It passes only when every item passes on both. Each item is one test against the real built `ccxiu`, in a scratch git repository it makes itself. Items that need Ting run against the real installed `ccting`; on a machine without it, they report "not run", never "passed".

## Step 1: files

- **A1.** `edit-file` replaces an exact string and returns the new hash. A second edit that passes that hash as `base_hash` succeeds with no read in between.
- **A2.** `edit-file` with a wrong `base_hash` exits 4 and the file is unchanged, byte for byte.
- **A3.** `edit-file` with LF text on a CRLF file matches, and the file is still CRLF after the write. The same holds the other way round.
- **A4.** `write` with `base_hash: absent` on an existing file exits 1 and changes nothing. On a new file it creates the file and returns its hash.
- **A5.** `--dry-run` on every command writes nothing (the folder's tree hash is unchanged) and returns the planned change.
- **A6.** `batch` with four items, the last of which fails its hash, changes nothing: all four files are byte-identical afterwards.
- **A7.** `batch` killed after its second file is written. The next `ccxiu` call in the repository finishes it or undoes it from its record, reports which, and leaves no half state.
- **A8.** `undo <batch_id>` restores every file of a finished batch.
- **A9.** Every exit code in `SPEC-xiu-surface.md` is shown by one case. Tokens saved, as `SPEC-xiu-surface.md` "Tokens saved" says:
  - every read call appends one record line, a refusal with 0;
  - a file is credited once per named session, at most 8 a call;
  - the line is absent by default, printed with `CCXIU_TOKENS_SAVED=1` and absent with `0` whatever the config says;
  - `stats --json` sums the calls and tokens the test made.

## Step 2: symbol edits

- **A10.** `edit <id>` changes only that symbol's lines. Every other byte of the file is unchanged.
- **A11.** `edit` whose new source does not parse exits 1, with the parser's line and column, and writes nothing.
- **A12.** `edit` on a name matching two symbols exits 1 and lists both ids.
- **A13.** After `edit`, Ting's `symbol <id>` answers the new source at once, with no wait for its watcher.

## Step 3: rename and delete

- **A14.** `rename Get Fetch` changes every verified reference and every test name that contains `Get` as a whole word, and leaves `GetUser` alone. Rust and Python fixtures.
- **A15.** `rename` where one target file changed after Ting answered exits 4 and writes no file. The changed file differs from Ting's index in size or modification time, which is when Ting re-indexes it (`SPEC-ting-xiu.md`, "Freshness").
- **A16.** `rename` lists the name-only (unverified) places in its answer and does not change them.
- **A17.** `delete` of a symbol that something reaches exits 1 and names the caller. `delete` of a symbol only tests reach exits 1 unless `allow_test_callers` is given.
- **A18.** `delete --cascade apply` removes a chain of three symbols left unreached, one by one, and stops at the first that is still reached. `--cascade preview` lists the same chain and writes nothing.

## Step 4: move and inline (Rust and Python)

- **A19.** `move` to another module rewrites every importing file. The project still builds (`cargo check`, or `python -m py_compile` on every changed file), and its tests pass under the sample's own test command.
- **A20.** `move` to a file that does not exist creates it with the right module header and imports.
- **A21.** `inline` of a one-expression function replaces every call, and the tests pass. With `--delete`, the definition is gone.

The A19–A21 probes run the sample project's own check commands directly in the throwaway repository: Rust uses `cargo check --offline` and `cargo test --offline`; Python uses `python3 -m py_compile` and a `python3 -c` probe. It sets an isolated `CARGO_TARGET_DIR`, `CARGO_NET_OFFLINE=true` and `PYTHONPYCACHEPREFIX`.

- **A22.** `inline` refuses, one case each, with the reason named: a body that defers or uses `Drop` order (Rust) or `finally` (Python); one that starts a thread or task; one that captures surrounding variables; one that returns several values; and one call whose argument has side effects.
- **A23.** `move` and `inline` on a language other than Rust and Python exit 3 with "not supported for <language> yet".
- **A24.** The Windows run passes the rows whose behaviour depends on the operating system: A1 to A9 (atomic writes and replacing a file, line endings, the batch record and recovery after a kill, exit codes) and A25 (paths and walls). The other rows are proven on macOS.

## Step 5

- **A25.** In a session with zone walls, `xiu_edit_file` on a path outside the walls is refused by the caller's zone guard. `xiu_rename` whose references reach outside the walls is refused by Xiu itself (exit 1, the zone guard's text). In both cases nothing is written.

## MOOT-aware mode (added 2026-12-10, ADR 0002)

- **A26.** With a stand-in `mootx01` first on the `PATH` that records its arguments (no MOOT running):
  - with the mode off, nothing is called;
  - with `CCXIU_MOOT=1`, a refused `edit-file` makes one call whose JSON has the refusal's kind and no path or text, and a clean write makes none;
  - a stand-in that fails or hangs changes neither the answer nor the exit code, and the call ends within the 5-second limit.

## Additional language coverage

The CLI acceptance target also contains separately run `parity_` rows using real Ting; these are not additional A-numbered items. The new rows cover the following fixtures, not every possible use of each language:

- `edit-file` and `write` on Python, Swift, TypeScript and Go use an indexed scratch repository. For each verb and language, a valid change is written with its new hash and no reason; a syntax-breaking change is refused with exit 1, the parser's line and column in the reason, and the file unchanged.
- Cascade delete in Swift, TypeScript and Go removes a same-file chain while retaining a shared callee. A root reached from another file is refused with exit 1 and no writes. The refusal reason contains the caller's id and file:line in the Swift and Go fixtures, which also list the name-only place as unverified; the TypeScript fixture checks the import's file:line. The rows do not require an exact reason sentence.
- A Go cross-package rename in a module is refused when Ting's answer is incomplete with `not-indexed`: exit 1, outcome `refused`, and a reason containing both `incomplete` and `not-indexed`. The module file and both source files remain byte-identical.
- Move and inline on Swift and TypeScript return unavailable with exit 3 and leave the files unchanged.
- A batch combining a symbol edit and a text-file edit writes both or neither in Python, Swift, TypeScript and Go; a stale hash leaves both unchanged.
- TSX has its own edit, delete and same-file rename fixtures. CRLF fixtures cover Python rename and Python and TypeScript delete, retaining CRLF in the resulting files.
- The `.pyi` fixtures use real Ting for edit, rename, delete, move and inline. A name is not found; an id is unavailable with exit 3, the not-indexed reason and the `edit-file` next step. Neither case writes a file.

## Install (added 2026-12-11, ADR 0005)

Deferred (Bob, 2026-12-23): A27 is not part of 1.0.0 or 1.1.0. It waits for ccvcslib to release `codechi-install`; ADR 0005 stands. Until then a release ships with this gap documented.

- **A27.** With a temporary home and stand-in `claude`, `codex` and `grok` programs first on the `PATH`, each recording its arguments:
  - `ccxiu install --target grok` places `ccxiu` in the home's `.local/bin`, makes one `grok mcp add ccxiu -- ccxiu serve --mcp` call, writes `.grok/skills/ccxiu/`, and touches neither Claude Code nor Codex;
  - with no terminal and neither `--target` nor `-y`, install wires no harness;
  - `--target cursor` exits 2, and nothing is written under `.cursor`;
  - a file at the skill path that install did not place is kept;
  - `ccxiu uninstall` makes one `grok mcp remove ccxiu` call and leaves the home as it was before install, with the kept file still there.
