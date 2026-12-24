# Mission: Code Chi Xiu

The target is `../CHARTER-xiu.md`. Done means every line of the charter's "what it does" and "always true" has landed, `make accept` passes (`ACCEPT-xiu.md`), and `ccxiu` 1.0.0 is released.

## Decided already

Do not reopen these.

- **Name:** Code Chi Xiu, binary `ccxiu`, launcher `codechi edit`. There is no second name.
- **Language and layout:** Rust, one Cargo workspace, one crate per lane (see `SETUP-xiu-team.md`), under the small-files rule.
- **Repository:** `codedaptive/xiu`. The development branch is `develop`; releases are published on `main`.
- **Platforms:** macOS on Apple Silicon (arm64), Linux and Windows, all from the first step. On macOS, `install.sh` refuses an Intel Mac and selects the arm64 build when running under Rosetta on Apple Silicon. Run on Windows for real on gammaAI (`ssh gammaAI`, PowerShell, MSVC, rustc 1.100, git, `gh` logged in), with the script Tensile and Temperare use (`scripts/windows_run.sh`, `make windows-run`).
- **Its own tools:** a `tao.toml` taking `standard@1` and `house@2`, a `jin.toml` with unit, zone and integration levels, and `ccjin` for every test run. The shared flags and exit-code rules come from `CLI-SPEC-codechi.md` v0.2.
- **No index of its own.** Every question about the code goes to Code Chi Ting through `SPEC-ting-xiu.md`. Xiu writes files only. It writes no git history, so it has no `ccvcslib` dependency.
- **Tokens saved.** Like every tool, it records a tokens-saved estimate for every call and sums it in `ccxiu stats`. The line in the output is off by default. How it is counted and switched: `SPEC-xiu-surface.md`, "Tokens saved".
- **First languages for `move` and `inline`:** Rust and Python. Others come later, one at a time. `edit`, `rename` and `delete` work for every language Ting answers for.

## Steps, one at a time

Report progress at the end of each step.

1. **Files, with no Ting needed.**
   - `edit-file`, `write`, and `batch` for string edits, file moves and file deletes.
   - The hash guard and the new hash in every reply.
   - Atomic writes, including replacing a file on Windows.
   - Line-ending tolerance and `--dry-run`.
   - The batch undo record, and recovery after a kill.
   - The CLI and the MCP server (`ccxiu serve --mcp`).
   - The exit codes and the tokens-saved line.
   - `make accept` items A1 to A9, green on macOS and on the Windows run (A24).
2. **Symbol edits** (needs Ting part A).
   - `edit <symbol>`.
   - The parse check before writing.
   - Telling Ting which files changed.
   - Items A10 to A13.
3. **Rename and delete** (needs Ting part B).
   - `rename`, whole identifiers only, including test names that contain the old name.
   - `delete`, with `--cascade preview|apply`.
   - Items A14 to A18.
4. **Move and inline, for Rust and Python** (needs Ting part C).
   - `move`, with references and imports rewritten and the target file created.
   - `inline`, with every refusal reason and `--delete`.
   - Items A19 to A24.
5. **Release and wire in.**
   - Tag v0.1.0 and install `ccxiu`.
   - The caller's zone guard checks the paths in Xiu's MCP calls the way it checks Edit and Write. A Xiu call outside the caller's walls is refused, with the same message.
   - Use `ccxiu` to change code and Ting to read it.
   - Count the effect with the transcript count, before and after.

Steps 2 to 4 each wait for the matching part of `SPEC-ting-xiu.md` to be on Ting's develop. While one waits, the team builds the next thing that does not need Ting, and uses no stand-in for Ting.

## Not in this mission

- **Speculative edits with an impact report** (Gortex's `preview_edit` and `simulate_chain`).
- **`move` and `inline` for languages other than Rust and Python.**
- **Refactors Gortex lacks.**

Each of these is proposed after v0.1.0.
