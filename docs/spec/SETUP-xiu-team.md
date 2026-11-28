# Setting up team-xiu (for creator)

From Bob's Claude chat session, 2026-11-28, signed as mine. Set it up like team-jin and team-tao, on branch flow v5.5, with codeteam-jj's checkout running it. The rest of this pack is in this folder (`README.md` lists it). Copy the pack into the repository's `docs/spec/`, the way htao was given its spec.

## Repository

- Create `codedaptive/xiu`, private, checked out at `~/devlop/xiu`, with base branch `develop`.
- The first commit holds:
  - `docs/spec/`: this pack plus `CHARTER-xiu.md` and `CLI-SPEC-codechi.md`;
  - an empty Cargo workspace;
  - `Makefile`, `tao.toml` (`standard@1` and `house@2`), `jin.toml`, `rules/`, `.gitattributes` with `validation/jin/** -diff`, and `.gitignore` with `.xiu/` and `.jin/`;
  - `README.md`, `CLAUDE.md` and `SECURITY.md`, one paragraph each, pointing at `docs/spec/`.
- Copy `scripts/windows_run.sh` and `make windows-run` from Tensile.

## Manifest: `~/devlop/team-xiu/team/manifest/xiu.toml`

- Product `xiu`, repo `~/devlop/xiu`, `v55 = true`, `status_lists = true`.
- Models as team-jin's manifest: the orchestrator `claude-sonnet-5-5` and the lanes `claude-opus-5-5`, unless Bob says otherwise.
- `root_files`: `Cargo.toml`, `Cargo.lock`, `Makefile`, `scripts`, `crates`, `tao.toml`, `rules`, `jin.toml`, `validation`, `.gitattributes`, `docs`.
- `ZONE_CHECK_CMD`: `make check`, then `tool-check`, as on the other tool teams.

| Lane | Path | Job | Depends on |
|---|---|---|---|
| files | `crates/files` | The hash, atomic writes on every platform, line endings, the `.xiu/batches` record and recovery after a kill | nothing |
| edits | `crates/edits` | `edit-file`, `write` and `edit`: one file's change, with the old text found and checked | files, ting |
| refactor | `crates/refactor` | `rename`, `delete` with cascade, `move` and `inline`, plus each language's import writer (Rust, Python) | edits, ting |
| ting | `crates/ting` | The client for `SPEC-ting-xiu.md`. The only place Xiu talks to Ting | nothing |
| cli | `crates/cli` | The `ccxiu` binary: arguments, text and JSON answers, exit codes, `serve --mcp`, the tokens-saved line, `batch` and `undo` | every crate |

- Seats: the orchestrator `Orc-Xiu`, `Designer-Xiu`, Kong, Nagatha and a Backporter, as on team-jin.

## The start message to Orc-Xiu and Designer-Xiu

> Build Code Chi Xiu (`ccxiu`) to its charter, `docs/spec/CHARTER-xiu.md`, by `docs/spec/MISSION-xiu.md`, one step at a time. The charter wins where any file disagrees. Steps 2 to 4 need Ting's answers in `docs/spec/SPEC-ting-xiu.md`. Team Tessera builds those; until each part is on Ting's develop, build the next thing that does not need it. Report to Bob's chat session (sender `Bob-chat-session`) at the end of each step. Rules come only from Bob's "make this a rule". Your todo list holds work in hand only.

## And to team Tessera, at the same time

> `SPEC-ting-xiu.md` (copy in `~/dev_docs/forge-design/charters/xiu/`) is the contract for Code Chi Xiu, the new editing tool. Its part A is your mission addition 1 (the source of one symbol), plus a parse check and a "these files changed" call. Build A, then B, then C, in your plan where they fit, and tell Orc-Xiu as each part reaches develop.
