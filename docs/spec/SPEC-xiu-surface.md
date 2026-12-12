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
| `stats` / `xiu_stats` | `since? = 7d` | nothing (reads the tokens-saved record) | no |

**Every command takes `--dry-run`** (MCP: `dry_run: true`). It writes nothing and returns the same answer as a real run, with each change planned.

**`install` and `uninstall` are CLI only.** They have no MCP tool and touch no repository, so they take no `--repo` and record no tokens saved. Their `--dry-run` lists what would be placed, wired or removed and changes nothing. Their contract is in "Install".

**The paths a call will write** are its `path` and `target_path` arguments, plus every path in `items[]`. codeteam-jj's zone guard reads these from the MCP call before it runs. For `rename`, `move`, `inline` and `delete`, the paths are known only after Ting answers. So in a session where `CODETEAM_ZONE_WALLS` is set, Xiu itself refuses any write outside those walls (exit 1, the same text the zone guard prints) before writing anything.

## Answer

```json
{"verb":"edit","ok":true,"outcome":"written|planned|refused|stale|unavailable",
 "files":[{"path":"crates/a/src/x.rs","old_hash":"…","new_hash":"…","lines_changed":[12,19],"eol":"lf|crlf"}],
 "batch_id":"…","reason":"…","candidates":[…],"next":"…","tokens_saved":0}
```

- `new_hash` is in every written file's entry, so the next call can pass it as `base_hash` without reading again.
- `reason` is filled on every refusal, in one plain sentence that names the cause.
- `candidates`, on a refusal for an ambiguous name (any command that takes a symbol, and batch `edit` items), lists each match as `{"id","file","start_line"}`, in Ting's order. The text prints one line for each: `candidate: <id> (<file>:<start_line>)`. Ids can repeat, so the line tells them apart.
- `next` is the next step, as in the other tools.
- The text output ends with `next: <step>`.
- When the tokens-saved line is switched on, it is printed just before that last line (see "Tokens saved"). `tokens_saved` is in the JSON answer either way.

## Tokens saved

- **The record.** Every call whose command was read (every exit but 2) appends one line to `~/.local/state/ccxiu/savings.jsonl` holding:
  - the time;
  - the repository root;
  - the verb;
  - the session (a plain `CODETEAM_SESSION`, else empty);
  - the files credited;
  - the estimate.

  A call that wrote nothing (a refusal, a dry run) records 0. Recording does not depend on the switch below. At 16 MiB the log becomes `savings.jsonl.1`, replacing the older one. A failure to write the record is silent and never changes the answer or the exit code.
- **The estimate.** Characters / 4, rounded half up. The baseline is each changed file's size before the write: the read the agent did not make.
  - A file the call created counts 0.
  - `undo` credits 0, and so does every file that recovery restores: the agent asked for neither read.
  - At most 8 files are credited a call.
  - Within a named session, each file is credited once.
  - The estimate is the baseline less the answer's own size, and never below 0.
- **The switch.** It decides only whether the line is printed; it never stops the record. The first that applies decides:
  1. `CCXIU_TOKENS_SAVED=1` or `0` (any other value is ignored);
  2. `savings_line = true` or `false` in `~/.config/ccxiu/config.toml`;
  3. a plain `CODETEAM_SESSION` turns it on;
  4. otherwise it is off.
- **The line** is the plain string `[ccxiu] saved ≈ N tokens (estimate)`, with no instruction to the agent.
- **`stats`** sums the record from the start of `--since` (`<n>d`, `<n>h` or `YYYY-MM-DD`; default 7 days), per repository and in total.
  - It works whether the line is on or off.
  - Its text says the figures are estimates and how they are counted.
  - JSON: `{"since", "repos":[{"repo","calls","tokens_saved"}], "total":{"calls","tokens_saved"}, "estimate":"<how counted>"}`.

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
  - write each file atomically, then record the batch under `.xiu/batches/<batch_id>.json` with each file's old content (for a link, its link text: see "Paths, links and folders");
  - delete the record when every file is written.
  - The batch id is the SHA-256 of the canonical item list, so a repeat of the same batch is recognised.
  - **Which failure answers.** A batch is checked in two passes, and the first failing item in the list answers. Nothing is written either way.
    1. Before any item is planned, every item's paths are checked: against the root, the walls and any record left outside them (see "Paths, links and folders"). Each move's destination is checked too. Only when every item's paths have passed is Ting asked, if any item is an `edit`.
    2. Then the items are planned in order. In this pass a file can be stale, missing or under a file, or its old text not found.
- **A run killed part-way** is finished or undone from its record on the next `ccxiu` call in that repository. That recovery is reported.
- **`.xiu/`** is local and ignored by git. Deleting it loses only the undo records.
- **Line endings:** text given with LF matches a CRLF file, and the reverse. What is written uses the file's own endings.
- **Before anything is written,** every changed file's new content goes to Ting's parse check (`SPEC-ting-xiu.md` A3). A file that no longer parses refuses the whole call.
- **After every write,** Xiu sends Ting the changed paths (A4).

## Paths, links and folders

- **Paths as given.** A path in a call, or in a batch record, is relative to the repository root. A path that is empty, absolute, names the root itself or has a `..` part is refused (exit 1) before anything is resolved. A reason names paths relative to the root.
- **The root first, then the walls.** Every path a call names or reaches is resolved, with every link in the folders on the way followed, and checked against the repository root. A path that resolves outside the root is refused (exit 1), whether or not walls are set. So is a path through a folder link whose target is gone, since it cannot be followed, whether or not a hash was given; in a batch it fails in the first pass. The folders are followed from the root down, and the first link that leads outside the root decides: the path is refused as leading out of the repository, and nothing beyond that link is looked at. A link whose target is gone is judged by its own text, read from the link and not followed: if the text leads outside the root, the path leads out of the repository; otherwise the path is under a link whose target is gone. A missing folder that is not a link is a missing file, as below. When the call deletes or moves a path that is itself a link, that last link is not followed: the link's own location is what is checked, and its target may be gone or lie outside the root. Only then are the walls (`CODETEAM_ZONE_WALLS`) checked. `.xiu/` is not held to the walls, but it must resolve inside the root. For `undo`, the paths are the files in its record.
- **Paths in an answer** are shown in their plain form. On Windows that is `C:\...` or `\\server\share\...`, never the verbatim `\\?\` form used internally.
- **Links.** Whether a path is a link is decided by looking at the path itself without following it, both when a batch is prepared and when it is undone or recovered.
  - The record keeps a link's target text, read without following the link, never the bytes it leads to. Its hash is the SHA-256, in lowercase hex, of the five bytes `link:` followed by the target text's bytes as the system gives them (on Unix, readlink's raw bytes). The prefix keeps a link's hash apart from the hash of a file holding only the target text. A given hash is checked against what is actually at the path: a regular file's bytes, or a link's `link:` form. If it does not match, the call is stale (exit 4). A regular file whose bytes match is taken, recorded and undone as that file, even when its bytes happen to read `link:` and a target text.
  - Undo and recovery put a link back as a link, with the text recorded. They never write a regular file where a link was, and never read bytes through one. The link text is put back as recorded; only the link's own location is checked against the root and the walls.
  - Moving a link moves the link itself: a link with the same text is made at the destination, and its target is never read. This holds when the target is gone or lies outside the root.
  - Deleting a link removes the link, never its target. A link whose target is gone is still there, and deleting it removes it. A file is missing only when nothing at all is at its path. When nothing is there and the call gave a hash for it (`base_hash` or `expected_hash`), the call is stale (exit 4): the caller's view of the file is out of date. When no hash was given, it is refused as missing (exit 1).
  - On Windows, an undo or recovery that would put back a link is refused whole (exit 1), with nothing done.
- **Folders.**
  - A `write`, and the destination of a move, creates any missing parent folders, inside the root and the walls.
  - A parent that is a regular file is refused (exit 1).
  - A call that fails after creating folders removes only the folders it created.
  - A `write`, `edit-file` or delete aimed at a folder is refused (exit 1).
  - A `write` with `base_hash` `absent` onto anything already at the path, a folder included, is refused (exit 1), and the reason says what is there.
  - Exit 5 is only for the disk or file system actually failing.
- **A dry run** checks all of this and gives the same answer the real run would, writing nothing.
- **Walls and records left by a killed run.** With walls set, a run never touches a path outside them, recovery included.
  - A pending record whose paths are all inside the walls is recovered as usual.
  - A pending record that names a path inside the root but outside the walls is left whole. Each call reports it: its batch id, its outside paths and `next: recover it from a session without walls`.
  - Only a call whose own paths overlap that record's paths is refused (exit 1). Two paths overlap when they are equal, or one is a folder that holds the other.
  - Every side of the record counts, inside the walls too. Paths are compared as written, joined to the root, and also in their resolved forms wherever both resolve; either overlapping refuses. A link that the record deletes or moves, at its source or its destination, counts at its own location only.

## MOOT-aware mode

Code Chi Xiu changes code; MOOT (https://mootx01.ai) remembers across runs. With this mode on, Xiu files what a team would want to learn from over time into MOOT. That covers:
- which changes agents keep getting refused, and why;
- how often a file changed under them (stale);
- when Ting could not answer;
- what had to be recovered or undone.

Xiu never reads MOOT back: finding the trend is MOOT's job.

- **The switch.** Off by default. `moot = true` in `~/.config/ccxiu/config.toml` turns it on. `CCXIU_MOOT=1` or `0` decides it for one call, whatever the config says; any other value is ignored. MOOT is present when `mootx01` is on the `PATH`.
- **Events.** A call files one memory when it met any of these:
  - a refusal (exit 1), with its kind;
  - a stale file (exit 4);
  - Ting not available or not answering (exit 3);
  - a disk failure (exit 5);
  - a recovery;
  - an `undo`;
  - a write whose parse check was not run;
  - a write Ting was not told of.

  A call that met none of these files nothing. In `serve --mcp`, each tool call is a call.
- **The trend.** On the first call of a day, for each repository, Xiu files the previous day's summary from the tokens-saved record: calls per verb and tokens saved. `~/.local/state/ccxiu/moot-days` holds one line per day and repository already filed.
- **What a memory holds.** One JSON object, `format` 1:

  ```json
  {"format":1,"tool":"ccxiu","version":"…","time":"…","repository":"<root id>","verb":"…","outcome":"…","exit":0,
   "kind":"<refusal kind or null>","languages":["rs"],"files":2,"recovered":0,"ting_told":true,"parse_checked":true,
   "session":"<plain CODETEAM_SESSION or null>"}
  ```

  - The root id is the first 16 hex characters of the SHA-256 of the repository root's absolute path.
  - The refusal kinds are a fixed list of short names that the cli crate keeps in its `INTERFACE.md`. One example is `old_text_not_found`.
  - A summary memory has `"kind":"summary"` and `{"day", "calls":{"<verb>":n}, "tokens_saved"}` in place of the event fields.
- **Never sent:**
  - file contents;
  - old or new text;
  - source;
  - symbol names or ids;
  - paths;
  - the reason's sentence.

  Counts, kinds and file extensions only.
- **How it reaches MOOT.** Each memory is one call to MOOT's own command line:

  ```
  mootx01 query file_memory --json --content <json> --subject "ccxiu <root id>" --location tools/ccxiu/<root id>
    --kind structured_json --sensitivity normal --exportability private
  ```

  It runs after the answer is written and the exit code chosen. All the filings of one call share a 5-second limit, past which the program is killed. Any failure is silent: a missing program, a non-zero exit or a timeout produces no line, no retry and no queue.
- **Unchanged without MOOT.** With the mode off, or `mootx01` not on the `PATH`, Xiu looks for no program, spends no time and says nothing. With both, the answer, `--json`, the exit code and the files written are exactly as they would be with the mode off.
- **Where it lives.** In the cli crate, which alone knows when a call is over. It adds no crate dependency.

## Install

`ccxiu install [--target claude,codex,grok] [-y] [--dry-run]` and `ccxiu uninstall [--dry-run]`, as the other Code Chi tools install. The harness wiring comes from ccvcslib's `codechi-install` crate; Xiu writes none of its own.

- **The binary.** Install places the running `ccxiu` as `~/.local/bin/ccxiu` (Windows: `%USERPROFILE%\.local\bin\ccxiu.exe`), with no root, no link and no second name. Run from a package-manager prefix (`/opt/homebrew`, `/usr/local`), it places nothing and goes on to the harnesses.
- **The harnesses.** Install offers each harness it finds on this machine, one at a time, and changes nothing for a harness without a yes:
  - Claude Code;
  - Codex;
  - Grok Build. Its CLI and its desktop app both read `~/.grok`, so one yes covers both.

  It never offers Cursor and never writes `~/.cursor`.
- **What a yes writes.** For each harness:
  - an MCP server named `ccxiu` that runs `ccxiu serve --mcp`, added through the harness's own command where it has one. For Grok Build that is `grok mcp add ccxiu -- ccxiu serve --mcp`, a stdio server written to `~/.grok/config.toml` at the default user scope;
  - Xiu's skill, which tells an agent when to reach for Xiu. Its text is compiled into the binary, and it goes where the harness reads user skills (Grok Build: `~/.grok/skills/ccxiu/`).
- **How the harnesses are chosen.** `--target` names the harnesses to wire and asks nothing. `-y` wires every harness found and asks nothing. With neither, and no terminal to ask at, install wires no harness, and its `next:` line names `--target`.
- **The record.** Install records each file it placed and each MCP entry it added in `~/.local/state/ccxiu/install.json`.
  - A file at a path install would write that the record does not name is kept, with a line `kept <path>: it was not placed by ccxiu install`, and the run still exits 0.
  - An MCP entry named `ccxiu` that the record does not name is kept the same way.
- **Safe to repeat.** A second install with the same answers changes nothing and says so.
- **Uninstall** removes each MCP entry the record names, through the harness's own command where it has one (`grok mcp remove ccxiu`). It then removes each file the record names, and the record last. It removes nothing else: the tokens-saved record, the config and every kept path stay. The running binary is the last file removed.
- **Exit codes.**
  - 0: done, kept paths included.
  - 1: a folder on the way to a path install writes is a link or is not a folder; nothing is placed.
  - 2: the arguments could not be read, an unknown `--target` name (`cursor` among them) included.
  - 5: a write, a removal or a harness's own command failed. `next` names the step that failed. Steps already done stay done and stay in the record, so running the command again finishes the job.
