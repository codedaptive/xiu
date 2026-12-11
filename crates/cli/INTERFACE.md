# INTERFACE: cli

What the binary `ccxiu` offers an agent. The rules behind it are in `docs/spec/SPEC-xiu-surface.md` and
`docs/spec/CLI-SPEC-codechi.md`. `ccxiu --help` prints the same commands and flags.

## The command line

```
ccxiu [--json] [--quiet|-q] [--repo <path>] <command> <main arguments> [--dry-run] [--<argument> <value>]
ccxiu serve --mcp
ccxiu stats [--since <span>] [--json]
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
| `stats` | none; it takes `[--since <n>d\|<n>h\|YYYY-MM-DD]`, needs no repository and no Ting, and ignores `--repo` |

A main argument given as a flag exits 2. Every other argument is `--<name>` with `_` written as `-`, then its value
(`--old-string x`, or `--old-string=x`). A flag argument (`--dry-run`, `--replace-all`) is bare, or followed by `true`
or `false`. Every command takes `--dry-run`. A word that fits no argument, an argument given twice and a missing
required argument exit 2.

`batch` takes `--items '<JSON array>'`, not empty. Each item is an object with an `op`:
`edit {symbol, old_source, new_source}`, `edit_file {path, old_string, new_string, replace_all?, base_hash?}`,
`move_file {path, destination?, expected_hash?}` or `delete_file {path, expected_hash?}`.

Environment: `CODECHI_REPO` (the repository when `--repo` is not given; the default is the current folder),
`CODECHI_FORMAT` (`text` or `json`; any other value exits 2) and `CODECHI_NO_COLOR=1`. `CODETEAM_ZONE_WALLS`: the zone walls, passed to the files crate for `batch`, `undo`, recovery, `edit-file` and `write`; unset or empty means no walls (the repository root still fences). `edit-file` and `write` refuse a target outside the walls before they read the file, on a dry run too: exit 1, `refused`, `files` empty, reason `<target>: outside the zone walls: <path>`. A link inside the walls that leads out of them is refused on a dry run too, with the same reason as the real run. `write` and `edit-file` check the resolved target, a final link followed, with `files::check_target` before the file is read. A flag beats its variable. The
repository must be a folder, or the command exits 2.

## The answer

One answer per command. As JSON:

| Key | Holds |
|---|---|
| `verb` | the command's name |
| `ok` | true for `written` and `planned` |
| `outcome` | `written`, `planned`, `refused`, `stale`, `unavailable` or `failed` |
| `files` | always there; each `{path, old_hash?, new_hash?, lines_changed, eol?}` |
| `batch_id` | the batch's id, on `batch` (written or planned) and on `undo` |
| `reason` | why nothing was written; or, on a written or planned answer, a check that was not run, or Ting not told of the change, and why; the "Ting was not told" note can appear on any outcome after a recovery |
| `candidates` | names the caller may have meant; only when there are some |
| `recovered` | a list with one `{batch_id, action}` per batch a killed run left half-done; `action` is "undone", or "would be undone" under `--dry-run`; the key is there only when the list is not empty. A recovery that stops (a record it refuses, or a disk failure) answers the command instead; that answer carries `recovered` for the batches undone before the stop and exits with the stop's code. A call that fails a usage check (exit 2) recovers nothing and changes nothing |
| `kept` | a list with one `{batch_id, paths}` per pending record that walled recovery left whole because it names paths outside the walls; `paths` are relative to the repository, with `/`; the key is there only when the list is not empty, and then `next` ends with `recover it from a session without walls` |
| `next` | the next step |
| `tokens_saved` | the tokens this answer saved; 0 for a call that wrote nothing |

`lines_changed` is `[first, last]` (1-based) or `[]`. `eol` is `lf` or `crlf`. A key marked `?` appears only when it
holds something.

As text, one item per line: `<verb>: <outcome>`, then `file <path> <hash>` for each file (no hash when `new_hash` is
absent), `batch_id: <id>`, `reason: <why>`, `candidate: <name>` for each, one `recovered: batch <id> undone` line per recovered batch (`would be undone` under `--dry-run`), one `kept: batch <id> outside the walls: <path> <path>` line per kept record (after the `recovered` lines), the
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
itself, has a `..` part, sits under a parent that is a file, sits under a folder whose link leads outside, or under a dangling folder link (reason `<target>: is under a dangling symlink: <link>`: `<target>` the absolute path in the repository's canonical form, `<link>` the link's path as written, e.g. `a/gone` for `a/gone/x.txt` with `a -> d`; a dry run answers the same), or is
itself a link that leads outside or cannot be resolved, or, when `CODETEAM_ZONE_WALLS` is set, lies outside the walls (reason `<target>: outside the zone walls: <path>`; nothing written). On Windows a path in an answer is shown in plain form (`C:\...` or `\\server\share\...`), never with the `\\?\` prefix.

A `write` makes the folders missing above its path, inside the repository and the zone walls; a dry run answers as the real write and makes nothing; a missing folder outside the walls is refused. `edit-file` on a missing folder is refused (exit 1) as a missing file, naming the path, or stale (exit 4) when `base_hash` is given.

The hash guard runs before anything is matched: a `base_hash` that differs, or is given for a missing file, is `stale`
(exit 4). `base_hash absent` is for `write` only: on `edit-file` it exits 2, and on `write` over an existing file it
is refused.

`edit-file` needs an existing UTF-8 file; a missing file is refused (exit 1) naming the path. `old_string` and
`new_string` are put in the file's own line ending before they are matched, so the file keeps its ending. `write`
over an existing file that holds a line break also takes that file's ending.

The edits crate sends the new content to Ting's parse check before any write, dry runs included, when Ting answers part A. A file that would not parse is refused (exit 1) with the first error's line and column as the edits crate reports them. If Ting is not reachable, fails, or has no parser for the file, the write goes ahead and `reason` says the parse check was not run. An answer from another folder's index is refused. After a good write the edits crate tells Ting of the change (A4). If Ting is not told, the write still stands, `reason` says Code Chi Ting was not told of the change (joined to any parse-check note with "; "), and the next line is `run ccting changed <path> once Code Chi Ting answers, or let its watcher catch up`.

After a recovery that put files back, Ting is told once of the restored paths (not under `--dry-run`). If it is not told, `reason` says why, and the catch-up `run ccting changed <paths> …` is `next` on a written answer (restored paths, then the paths written) or follows the command's own `next` on any other answer. This holds on a recovery's stop answer too: Ting is told of the files put back before the stop.

A write is atomic and stays inside the repository and the zone walls: `create` when `base_hash` is `absent`, replace otherwise; `write` with `base_hash absent` is checked as a create: anything at the path, any link included, is Exists (exit 1). A link at the target is written through, so it stays a link. A path the files crate refuses (outside the repository or outside the zone walls (by its resolved target, on a dry run too, before the file is read)) is `refused` (exit 1); a disk failure is `failed` (exit 5).

## Commands not yet run

The symbol commands: `edit` needs part A of Ting, `rename` and `delete` part B, `move` and `inline` part C. Each
exits 3 when `ting::answers` is false for its part, and exits 2 "not in this build yet" when it is true.

## batch and undo

`batch` and `undo` run on the files crate's batch writer. Before each command that works in the repository, every
batch a killed run left half-done is undone (`recovered`), inside the zone walls when `CODETEAM_ZONE_WALLS` is set. A record recovery cannot undo stops the command with refused (exit 1), or failed (exit 5) on a disk failure, listing the batches undone before it. With walls set, a record that names paths outside them is kept, not undone, and does not stop the command (`kept`). A call whose own paths overlap a kept record's sides is refused (exit 1). A side is each path the record names, the ones inside the walls included. A link side that the record deletes or moves (source or destination) is compared at its own location only, never followed. This check runs for the whole call before the command runs for `write`, `edit-file` and `undo`, and answers with the first kept record that any of the call's paths overlaps; a `batch` checks each item's paths against the kept records in its first pass, naming `item <n>: `. Overlap is equal paths, or one a folder holding the other, compared as plain paths under the canonical root always, and as the places `files::resolve_path` gives where it gives any; a path under a dangling link is still compared by its plain form; the reason names the call's path, the batch and the kept paths, and `next` is `recover it from a session without walls`. Every other call goes on. An undo's paths are the files its own record names, read without writing before recovery runs: `undo` of a pending id is refused as pending, and of a record that names a path outside the walls is refused.

A batch is checked in two passes, the first failing item in list order answering each. (1) Before planning, each item in list order has its paths checked against the repository root, the zone walls and the kept records, a `move_file` destination too (the source first); its missing parent folders too: `files::check_new_folders` checks them: one above the zone walls refuses with `item <n>: `, reason `<destination>: outside the zone walls: <folder>`, and one that cannot be read is a disk failure (`failed`, exit 5), reason `item <n>: could not resolve <destination>: <os error>`; a refusal (exit 1) names `item <n>: `, before any record is read, even when a record of the batch exists. `edit` items name no paths; once every item has passed, the first `edit` item is refused (exit 1, `item <n>: `, not in this build yet) when Ting answers part A, and the batch answers unavailable (exit 3) when it does not. (2) Then the items are planned in order: stale, missing, under a file or at a folder, old text not found; these planning refusals name only the path. A `delete_file` item and a `move_file` source are checked at their own location only: a link there is removed or moved as itself, and its target is not checked, so a dangling link or one leading out of the repository is removed or moved like any other path. A `move_file` destination is normalised by text and checked without following a link at it: a link at it, leading out or dangling, is answered in pass 2 as `<dest> already exists` (a move never replaces anything); a dangling folder link above it is judged by its own text: text leading outside the root answers ``item <n>: `<dest>` leads out of the repository.``, otherwise `item <n>: <dest>: is under a dangling symlink: <link>`. A `..` part in any batch path, a `move_file` destination included, is refused in pass 1 with `item <n>: `: a `..` that climbs above the root answers ``<path> leads out of the repository.``, any other answers ``<path> has a `..` part; give the path from the repository root without one.`` A `move_file` or `delete_file` of a symlink uses `files::link_hash` of the link's own target text as its default old hash; the link is moved or deleted as itself and never read through, and its `old_chars` is 0. A moved link has a link with the same text made at the destination, its target is never read, and `undo` puts it back as a link. A `move_file` or `delete_file` source, or an `edit_file` target, under a file or at a folder is refused (exit 1) before it is read, with nothing written and no record; the planning refusals run after the repeat check, so a repeat still changes nothing; nothing is written either way. Its reason names the path, without the `item <n>:` prefix. A `delete_file` path, `move_file` source or `edit_file` path under a folder link that leads out of the repository, or under a dangling folder link, is refused (exit 1) in pass 1 with `item <n>: `, before any record, hash or not; a dangling folder link's reason is `item <n>: <path>: is under a dangling symlink: <link>` for each of the three, and one leading out reads ``item <n>: `<path>` leads out of the repository.``. A `move_file` source or `delete_file` path with nothing at it, its folder missing included (a folder that is not a link), is `stale` (exit 4) when the item gives `expected_hash` and refused as missing (exit 1) when it does not; a path outside the root or the walls is refused in pass 1, a path under a file in pass 2. A `move_file` makes its destination's missing parent folders inside the root and the walls (walls checked in pass 1); a parent that is a file is refused (exit 1). A batch that touches a path outside the zone walls is refused (exit 1) in pass 1, naming `item <n>: `, with nothing written and no record. A repeat of a finished batch changes nothing and lists the files its record names; it saves nothing: it is logged with `"files":[]` and `"baseline_tokens":0`, and it uses up no session credit.

## serve --mcp

`ccxiu serve --mcp` speaks JSON-RPC 2.0 over stdio, one message per line, and ends when stdin ends (exit 5 if stdin or
stdout fails). It answers `initialize`, `ping`, `tools/list` and `tools/call`; a message without an id gets no reply.

The tools are `xiu_edit_file`, `xiu_write`, `xiu_edit`, `xiu_rename`, `xiu_move`, `xiu_inline`, `xiu_delete`, `xiu_batch`, `xiu_undo` and `xiu_stats`. Each
takes its command's named arguments, the main arguments too, plus `dry_run`; `xiu_stats` takes `since`. A call answers `content` (the answer's
JSON as text), `structuredContent` (the answer's JSON) and `isError`, true when the answer is not `ok`. `xiu_stats` answers `structuredContent` with the same JSON as `ccxiu stats --json`, and is never `isError`. An unknown tool,
or arguments that fail the command's checks, answer error -32602. Unknown methods answer -32601 and text that is not
JSON answers -32700.

## The tokens-saved line

The line, printed before `next:` in a text answer, is:

`[ccxiu] saved ≈ N tokens (estimate)`

N is grouped by commas. Tokens are characters / 4, rounded half up. N is the tokens of the changed files read whole, as
they were before the write, less the tokens of the answer as printed without the count (under `--json`, without the
`tokens_saved` key), and not below 0. A file the call created counts 0 but is still credited. A repeat of a finished batch changed nothing, so it counts 0.

- The line is off by default. `CCXIU_TOKENS_SAVED` set to `1` or `0` decides first (any other value is ignored); else
  `savings_line = true|false` in `~/.config/ccxiu/config.toml`; else a plain `CODETEAM_SESSION` turns it on.
- `tokens_saved` is in every JSON answer, whether the line is on or off.
- Every call of a command that works in the repository (every exit but 2) is recorded, whether it wrote or not, when a
  home folder is known. A call that wrote nothing (a refusal, a dry run, a repeated batch, a stale or unavailable answer, a failure) is
  logged with `"files":[]` and `"baseline_tokens":0`, and counts 0. A call with no session, or one that is not plain,
  is logged with `"session":""` and credits its changed files, at most 8, unless the call is a repeated batch. A named session credits each file once, by
  absolute path. A write whose files were all credited before in that session is also logged with `"files":[]` and
  `"baseline_tokens":0`, and counts 0. When the line is on, a call that counts 0 prints `saved ≈ 0`.
- The config's only key is `savings_line`. Any other key, `state` included, means the file is ignored with one warning
  on stderr (none under `--quiet`); so does a file that cannot be read or parsed.
- `~/.local/state/ccxiu/savings.jsonl` gets one line per call (every exit but 2): `time`, `folder`, `verb`, `output_tokens`,
  `baseline_tokens`, `session`, `files`. At 16 MiB it becomes `savings.jsonl.1`, replacing the older one. A link at the
  log's path stops the write; a failure to write is silent.
- The home folder is `HOME`, else `USERPROFILE`; on Windows `USERPROFILE` first.

## stats

`ccxiu stats [--since <span>]` sums `savings.jsonl.1` and `savings.jsonl` per folder, from `--since` (default 7 days).
`<span>` is `<n>d`, `<n>h` or `YYYY-MM-DD` at UTC midnight; anything else exits 2. It needs no repository and no Ting,
and exits 0 with an empty log. As JSON:

`{"since","repos":[{"repo","calls","tokens_saved"}],"total":{"calls","tokens_saved"},"estimate"}`

`repos` is ordered by `tokens_saved`, largest first. The text answer ends with `next:`.
