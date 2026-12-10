# INTERFACE: cli

What the binary `ccxiu` offers an agent. The rules behind it are in `docs/spec/SPEC-xiu-surface.md` and
`docs/spec/CLI-SPEC-codechi.md`. `ccxiu --help` prints the same commands and flags.

## The command line

```
ccxiu [--json] [--quiet|-q] [--repo <path>] <command> <main arguments> [--dry-run] [--<argument> <value>]
ccxiu serve --mcp
```

The shared flags come before the command: `--help` (`-h`), `--describe`, `--version`, `--json`, `--quiet` (`-q`) and
`--repo <path>` (also `--repo=<path>`). An unknown flag before the command exits 2. `--describe` prints one line,
`ccxiu: change source code by name: ...`. `--version` prints `ccxiu 0.1.0`.

The main arguments are given by position, not by flag:

| Command | Main arguments |
|---|---|
| `edit` | `<symbol>` |
| `edit-file` | `<path>` |
| `write` | `<path>` |
| `rename` | `<symbol> <new_name>` |
| `move` | `<symbol> <target_path>` |
| `inline` | `<symbol>` |
| `delete` | `<symbol>` |
| `undo` | `<batch_id>` |
| `batch` | none; it takes `--items` |

A main argument given as a flag exits 2. Every other argument is `--<name>` with `_` written as `-`, then its value
(`--old-string x`, or `--old-string=x`). A flag argument (`--dry-run`, `--replace-all`) is bare, or followed by `true`
or `false`. Every command takes `--dry-run`. A word that fits no argument, an argument given twice and a missing
required argument exit 2.

`batch` takes `--items '<JSON array>'`, not empty. Each item is an object with an `op`:
`edit {symbol, old_source, new_source}`, `edit_file {path, old_string, new_string, replace_all?, base_hash?}`,
`move_file {path, destination?, expected_hash?}` or `delete_file {path, expected_hash?}`.

Environment: `CODECHI_REPO` (the repository when `--repo` is not given; the default is the current folder),
`CODECHI_FORMAT` (`text` or `json`; any other value exits 2) and `CODECHI_NO_COLOR=1`. A flag beats its variable. The
repository must be a folder, or the command exits 2.

## The answer

One answer per command. As JSON:

| Key | Holds |
|---|---|
| `verb` | the command's name |
| `ok` | true for `written` and `planned` |
| `outcome` | `written`, `planned`, `refused`, `stale`, `unavailable` or `failed` |
| `files` | always there; each `{path, old_hash?, new_hash?, lines_changed, eol?}` |
| `batch_id` | when the change was written as a batch |
| `reason` | why nothing was written; or, on a written or planned answer, a check that was not run |
| `candidates` | names the caller may have meant; only when there are some |
| `recovered` | `{batch_id, action: "undone"}`: a batch a killed run left half-done, undone before this call |
| `next` | the next step |
| `tokens_saved` | the tokens this answer saved; 0 when nothing is counted |

`lines_changed` is `[first, last]` (1-based) or `[]`. `eol` is `lf` or `crlf`. A key marked `?` appears only when it
holds something.

As text, one item per line: `<verb>: <outcome>`, then `file <path> <hash>` for each file (no hash when `new_hash` is
absent), `batch_id: <id>`, `reason: <why>`, `candidate: <name>` for each, `recovered: batch <id> undone`, the
tokens-saved line, and last `next: <step>`.

## Exit codes

| Code | Outcome |
|---|---|
| 0 | `written` or `planned` |
| 1 | `refused` |
| 2 | the command or its arguments could not be read |
| 3 | `unavailable`: Ting is not available, or does not answer what the command needs |
| 4 | `stale` |
| 5 | `failed`: the disk or file system failed |

An unreadable command line prints nothing on stdout. Stderr gets `ccxiu: <why>` and `next: ccxiu --help`.

## edit-file and write

Paths are relative to the repository. A path is refused (exit 1) when it is empty, absolute, names the repository
itself, leaves the repository with `..`, sits in a folder that does not exist or whose link leads outside, or is
itself a link that leads outside or cannot be resolved.

The hash guard runs before anything is matched: a `base_hash` that differs, or is given for a missing file, is `stale`
(exit 4). `base_hash absent` is for `write` only: on `edit-file` it exits 2, and on `write` over an existing file it
is refused.

`edit-file` needs an existing UTF-8 file; a missing file is refused (exit 1) naming the path. `old_string` and
`new_string` are put in the file's own line ending before they are matched, so the file keeps its ending. `write`
over an existing file that holds a line break also takes that file's ending.

The new content goes to Ting's parse check before any write, dry runs included, when Ting answers part A. A file that
would not parse is refused (exit 1) with the first error's line and column, both 1-based. If Ting is not reachable,
fails, or has no parser for the file, the write goes ahead and `reason` says the parse check was not run. An answer
from another folder's index is refused.

A write is atomic: `create` when `base_hash` is `absent`, replace otherwise. A disk failure is `failed` (exit 5).

## Commands not yet run

The symbol commands: `edit` needs part A of Ting, `rename` and `delete` part B, `move` and `inline` part C. Each
exits 3 when `ting::answers` is false for its part, and exits 2 "not in this build yet" when it is true. `batch` and
`undo` exit 2 "not in this build yet".

## serve --mcp

`ccxiu serve --mcp` speaks JSON-RPC 2.0 over stdio, one message per line, and ends when stdin ends (exit 5 if stdin or
stdout fails). It answers `initialize`, `ping`, `tools/list` and `tools/call`; a message without an id gets no reply.

The tools are `xiu_edit_file`, `xiu_write`, `xiu_edit`, `xiu_rename`, `xiu_move`, `xiu_inline` and `xiu_delete`. Each
takes its command's named arguments, the main arguments too, plus `dry_run`. A call answers `content` (the answer's
JSON as text), `structuredContent` (the answer's JSON) and `isError`, true when the answer is not `ok`. An unknown tool,
or arguments that fail the command's checks, answer error -32602. Unknown methods answer -32601 and text that is not
JSON answers -32700.

## The tokens-saved line

Described in `~/devlop/tao/docs/spec/SPEC-savings.md`. In a text answer, before `next:`:

`[ccxiu] tokens saved ≈ N (P%) — this output ≈ X tok vs reading the F file(s) it changed ≈ B tok (estimate).`

followed by a request to tell the user the total. Tokens are characters / 4, rounded half up. X is the answer as
printed without the count: under `--json`, without the `tokens_saved` key. B is the changed files read whole, as
they were before the write; a file the call created counts 0 but is still credited.

- Only a `written` answer is counted, and only with `CODETEAM_SESSION` set to a plain name. A dry run is never counted.
- Each file is credited once per session, by absolute path, and at most 8 files per call.
- `~/.config/ccxiu/config.toml` holds `savings_line` and `state`, both true unless set. `savings_line = false` drops
  the line from text answers; `tokens_saved` stays in JSON. `state = false` reads and writes no log, so nothing is
  counted. A config file that cannot be read or parsed is ignored with a warning on stderr (none under `--quiet`).
- `~/.local/state/ccxiu/savings.jsonl` gets one line per counted call: `time`, `folder`, `verb`, `output_tokens`,
  `baseline_tokens`, `session`, `files`. At 16 MiB it becomes `savings.jsonl.1`, replacing the older one. A link at the
  log's path stops the write; a failure to write is silent.
- The home folder is `HOME`, else `USERPROFILE`; on Windows `USERPROFILE` first.
