# Mission: Code Chi Xiu

From Bob's Claude chat session, 2026-11-28, signed as mine. The target is `../CHARTER-xiu.md`. Done means every line of the charter's "what it does" and "always true" has landed, `make accept` passes (`ACCEPT-xiu.md`), and `ccxiu` v0.1.0 is released.

## Decided already

Do not reopen these.

- **Name:** Code Chi Xiu, binary `ccxiu`, launcher `codechi edit`. Bob named it on 2026-11-28. There is no second name.
- **Language and layout:** Rust, one Cargo workspace, one crate per lane (see `SETUP-xiu-team.md`), under the small-files rule.
- **Repository:** `codedaptive/xiu`, private, checked out at `~/devlop/xiu`. Base branch `develop`; the Backporter moves `main`.
- **Platforms:** macOS, Linux and Windows, all from the first step. Run on Windows for real on gammaAI (`ssh gammaAI`, PowerShell, MSVC, rustc 1.100, git, `gh` logged in), with the script Tensile and Temperare use (`scripts/windows_run.sh`, `make windows-run`).
- **Its own tools:** a `tao.toml` taking `standard@1` and `house@2`, a `jin.toml` with unit, zone and integration levels, and `ccjin` for every test run. The shared flags and exit-code rules come from `CLI-SPEC-codechi.md` v0.2.
- **No index of its own.** Every question about the code goes to Code Chi Ting through `SPEC-ting-xiu.md`. Xiu writes files only. It writes no git history, so it has no `ccvcslib` dependency.
- **Tokens saved.** Like every tool, it prints a tokens-saved line, counted the agreed way:
  - each file is credited once per session, at most 8 files per call;
  - the baseline is the file reads the agent did not make;
  - nothing is counted unless an agent session called (`CODETEAM_SESSION` set).
- **First languages for `move` and `inline`:** Rust and Python. Others come later, one at a time. `edit`, `rename` and `delete` work for every language Ting answers for.

## Steps, one at a time

Report to Bob's chat session (sender `Bob-chat-session`) at the end of each step.

1. **Files, with no Ting needed.**
   - `edit-file`, `write`, and `batch` for string edits, file moves and file deletes.
   - The hash guard and the new hash in every reply.
   - Atomic writes, including replacing a file on Windows.
   - Line-ending tolerance and `--dry-run`.
   - The batch undo record, and recovery after a kill.
   - The CLI and the MCP server (`ccxiu serve --mcp`).
   - The exit codes and the tokens-saved line.
   - `make accept` items A1 to A9, green on macOS and on the Windows run.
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
   - The Backporter tags v0.1.0, and creator installs `ccxiu`.
   - codeteam-jj's zone guard checks the paths in Xiu's MCP calls the way it checks Edit and Write. A Xiu call outside the caller's walls is refused, with the same message.
   - codeteam-jj's role text tells leads to change code with `ccxiu` and to read with Ting.
   - codeteam-jj counts the effect with the transcript count, before and after.

Steps 2 to 4 each wait for the matching part of `SPEC-ting-xiu.md` to be on Ting's develop. While one waits, the team builds the next thing that does not need Ting, and uses no stand-in for Ting.

## Not in this mission

- **Speculative edits with an impact report** (Gortex's `preview_edit` and `simulate_chain`).
- **`move` and `inline` for languages other than Rust and Python.**
- **Refactors Gortex lacks.**

Each of these is proposed to Bob after v0.1.0.
