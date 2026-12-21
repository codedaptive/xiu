# Using Xiu as a coding agent

Code Chi Xiu (`ccxiu`, launcher `codechi edit`) changes source code by name, so an agent can edit a symbol or refactor across files without first reading whole files. It asks Code Chi Ting for symbol locations and references; Xiu does not build its own index or write git history.

## Start here

1. Read the [charter](docs/spec/CHARTER-xiu.md) for the purpose and intended guarantees, and the [mission](docs/spec/MISSION-xiu.md) for the build steps and language scope.
2. Read the [command and MCP specification](docs/spec/SPEC-xiu-surface.md) for arguments, answers, safety checks and zone promises. The [Ting contract](docs/spec/SPEC-ting-xiu.md) describes the answers symbol operations need.
3. For implementation, start in [crates/](crates/): `files` handles hashes, atomic writes and batch recovery; `edits` plans file and symbol edits; `refactor` plans renames, deletes, moves and inlines; `ting` is the Ting client; `cli` assembles the commands and MCP server.

## Choose a command

Run `ccxiu --help` for the command line. Shared options, including `--repo <path>` and `--json`, precede the command. Use `--dry-run` on a command to plan without writing. `ccxiu serve --mcp` exposes the corresponding `xiu_` tools over stdio.

| Need | Command |
| --- | --- |
| Replace exact text in a file | `edit-file` |
| Create or overwrite a file | `write` |
| Replace a symbol's source | `edit` |
| Rename a symbol and its references | `rename` |
| Move a symbol, or inline a function | `move`, `inline` |
| Delete an unreached symbol, optionally with a cascade | `delete` |
| Apply a group of edits, file moves or deletes | `batch` |
| Restore a recorded batch | `undo` |
| See estimated tokens saved | `stats` |

Symbol operations need the corresponding Ting answers. File edits and writes can proceed without Ting; the answer reports when a parse check or notification could not be made. Move and inline support Rust and Python; other forms may be refused when they cannot be changed safely. Consult the surface specification for the exact arguments and limitations before calling a command.

## Read the answer

A successful write returns the new file hash; pass a known base hash to guard against overwriting a later change. A dry run plans a change without writing. Text answers end with a `next:` step; JSON gives structured results. Exit 0 means done or planned, 1 refused, 2 invalid command or arguments, 3 Ting unavailable or unable to answer, 4 stale file, and 5 a filesystem failure. Read the reason and next step before retrying.

Batch records support undo and recovery after an interrupted write. A delete cascade can stop after earlier members have already been removed; inspect the answer's removed list rather than assuming the entire cascade succeeded. The [surface specification](docs/spec/SPEC-xiu-surface.md) describes recovery, path boundaries and the details of each operation.
