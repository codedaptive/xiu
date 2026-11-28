# Spec: Code Chi Xiu's commands and MCP tools

Every command is a CLI verb and an MCP tool with the same name, prefixed `xiu_`. MCP runs through `ccxiu serve --mcp` (stdio). Each answer is plain text, or one JSON object with `--json` (MCP always gets JSON). The shared flags are `--help`, `--describe`, `--version`, `--json`, `--quiet` and `--repo <path>`, as in CLI-SPEC v0.2.

A **symbol** is named by Ting's id (`<repo-relative path>::<qualified name>`, see `SPEC-ting-xiu.md`), or by a name that Ting resolves to exactly one id. A name that matches more than one symbol is refused (exit 1) with the candidates listed.

A **hash** is the SHA-256, in lowercase hex, of the file's bytes on disk.

## Commands

| Command / MCP tool | Arguments | Writes | Needs Ting |
|---|---|---|---|
| `edit` / `xiu_edit` | `symbol`, `old_source`, `new_source`, `base_hash?` | the symbol's file | yes (A) |
| `edit-file` / `xiu_edit_file` | `path`, `old_string`, `new_string`, `replace_all?`, `base_hash?` | that file | no |
| `write` / `xiu_write` | `path`, `content`, `base_hash?` (`absent` means the file must not exist) | that file | no |
| `rename` / `xiu_rename` | `symbol`, `new_name` | every file holding a reference | yes (B) |
| `move` / `xiu_move` | `symbol`, `target_path` | source file, target file, every importing file | yes (C) |
| `inline` / `xiu_inline` | `symbol`, `delete?` | every calling file, and the definition when `delete` | yes (C) |
| `delete` / `xiu_delete` | `symbol`, `cascade? = off\|preview\|apply`, `allow_test_callers? = false` | the defining files | yes (B) |
| `batch` / `xiu_batch` | `items[]`, each `{op: edit\|edit_file\|move_file\|delete_file, ...}`; `move_file` and `delete_file` take `path`, `destination?` and `expected_hash?` | every item's file | for `edit` items only |
| `undo` / `xiu_undo` | `batch_id` | the files the batch changed | no |

**Every command takes `--dry-run`** (MCP: `dry_run: true`). It writes nothing and returns the same answer as a real run, with each change planned.

**The paths a call will write** are its `path` and `target_path` arguments, plus every path in `items[]`. codeteam-jj's zone guard reads these from the MCP call before it runs. For `rename`, `move`, `inline` and `delete`, the paths are known only after Ting answers. So in a session where `CODETEAM_ZONE_WALLS` is set, Xiu itself refuses any write outside those walls (exit 1, the same text the zone guard prints) before writing anything.

## Answer

```json
{"verb":"edit","ok":true,"outcome":"written|planned|refused|stale|unavailable",
 "files":[{"path":"crates/a/src/x.rs","old_hash":"…","new_hash":"…","lines_changed":[12,19],"eol":"lf|crlf"}],
 "batch_id":"…","reason":"…","candidates":[…],"next":"…","tokens_saved":0}
```

- `new_hash` is in every written file's entry, so the next call can pass it as `base_hash` without reading again.
- `reason` is filled on every refusal, in one plain sentence that names the cause.
- `next` is the next step, as in the other tools.
- The text output ends with `next: <step>`.
- The tokens-saved line is printed before it, counted as the mission says.

## Exit codes (CLI-SPEC v0.2: 0, 1 and 2 shared; 3 and up are Xiu's)

| Code | Meaning |
|---|---|
| 0 | Done, or planned under `--dry-run` |
| 1 | Refused: unsafe, ambiguous, would not parse, outside the walls, or the old text was not found |
| 2 | The command or its arguments could not be read |
| 3 | Code Chi Ting is not available, or does not answer the question this command needs |
| 4 | Stale: a file's hash differs from the one given |
| 5 | The disk or the file system failed. Nothing is left half-written; `next` says what to do |

## Writing

- **Atomic:** write a temporary file in the same folder, flush it, then rename it over the target. On Windows, use a replace that is atomic on the same volume.
- **A multi-file command or batch:**
  - check every file's hash and every target line first;
  - write each file atomically, then record the batch under `.xiu/batches/<batch_id>.json` with each file's old content;
  - delete the record when every file is written.
  - The batch id is the SHA-256 of the canonical item list, so a repeat of the same batch is recognised.
- **A run killed part-way** is finished or undone from its record on the next `ccxiu` call in that repository. That recovery is reported.
- **`.xiu/`** is local and ignored by git. Deleting it loses only the undo records.
- **Line endings:** text given with LF matches a CRLF file, and the reverse. What is written uses the file's own endings.
- **Before anything is written,** every changed file's new content goes to Ting's parse check (`SPEC-ting-xiu.md` A3). A file that no longer parses refuses the whole call.
- **After every write,** Xiu sends Ting the changed paths (A4).
