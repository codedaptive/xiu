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
| `move` / `xiu_move` | `symbol`, `target_path` | source file, target file, every importing file, and for a new target its parent module file or `__init__.py` | yes (B, C) |
| `inline` / `xiu_inline` | `symbol`, `delete?` | every calling file, and the definition when `delete` | yes (C) |
| `delete` / `xiu_delete` | `symbol`, `cascade? = off\|preview\|apply`, `allow_test_callers? = false` | the defining files | yes (B) |
| `batch` / `xiu_batch` | `items[]`, each `{op: edit\|edit_file\|move_file\|delete_file, ...}`; `move_file` and `delete_file` take `path`, `destination?` and `expected_hash?` | every item's file | for `edit` items only |
| `undo` / `xiu_undo` | `batch_id` | the files the batch changed | no |
| `stats` / `xiu_stats` | `since? = 7d` | nothing (reads the tokens-saved record) | no |

**Every command takes `--dry-run`** (MCP: `dry_run: true`). It writes nothing and returns the same answer as a real run, with each change planned.

**`install` and `uninstall` are CLI only.** They have no MCP tool and touch no repository, so they take no `--repo` and record no tokens saved. Their `--dry-run` lists what would be placed, wired or removed and changes nothing. Their contract is in "Install".

**The paths a call will write** are its `path` and `target_path` arguments, plus every path in `items[]`. The caller's zone guard reads these from the MCP call before it runs. For `rename`, `move`, `inline` and `delete`, the paths are known only after Ting answers. So in a session where `CODETEAM_ZONE_WALLS` is set, Xiu itself refuses any write outside those walls (exit 1, the same text the zone guard prints) before writing anything.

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

  A call that wrote nothing (a refusal, a dry run) records 0. Recording does not depend on the switch below. At 16 MiB a regular log file becomes `savings.jsonl.1`, replacing the older one; a folder or other non-file is not rotated. A failure to write the record is silent and never changes the answer or the exit code.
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
    2. Then the items are planned in order. In this pass a file can be stale, missing or under a file, or its old text not found. An `edit` item's file is known only from Ting's answer, so its root, walls and kept-record checks are made here, before it is read.
- **A run killed part-way** is finished or undone from its record on the next `ccxiu` call in that repository. That recovery is reported.
- **`.xiu/`** is local and ignored by git. Deleting it loses only the undo records.
- **Line endings:** text given with LF matches a CRLF file, and the reverse. What is written uses the file's own endings.
- **Before anything is written,** every changed file's new content goes to Ting's parse check (`SPEC-ting-xiu.md` A3). A file that no longer parses refuses the whole call.
- **After every write,** Xiu sends Ting the changed paths (A4).

## Paths, links and folders

- **Paths as given.** A path in a call, or in a batch record, is relative to the repository root. A path that is empty, absolute, names the root itself or has a `..` part is refused (exit 1) before anything is resolved. A reason names paths relative to the root.
- **The root first, then the walls.** Every path a call names or reaches is resolved, with every link in the folders on the way followed, and checked against the repository root. A path that resolves outside the root is refused (exit 1), whether or not walls are set. So is a path through a folder link whose target is gone, since it cannot be followed, whether or not a hash was given; in a batch it fails in the first pass. The folders are followed from the root down, and the first link that leads outside the root decides: the path is refused as leading out of the repository, and nothing beyond that link is looked at. A link whose target is gone is judged by its own text, read from the link and not followed: if the text leads outside the root, the path leads out of the repository; otherwise the path is under a link whose target is gone. A missing folder that is not a link is a missing file, as below. When the call deletes or moves a path that is itself a link, that last link is not followed: the link's own location is what is checked, and its target may be gone or lie outside the root. Only then are the walls (`CODETEAM_ZONE_WALLS`) checked. `.xiu/` is not held to the walls, but it must resolve inside the root. For `undo`, the paths are the files in its record.
- **Paths in an answer** are shown in their plain form. On Windows that is `C:\...` or `\\server\share\...`, never the verbatim `\\?\` form used internally.
- **Links.** Whether a path is a link is decided by looking at the path itself without following it, both when a batch is prepared and when it is undone or recovered. On Windows a link is a name-surrogate reparse point: a symbolic link or a junction. Other reparse points, such as cloud placeholders, deduplicated files and system-compressed files, are regular files.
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
  - A path Ting answers with, which may hold an inner `..` that files accepts (`read_within`), is compared at the place files resolves it to before the write. An empty, root, absolute or climbing path gives no overlap. The `..` refusal for a path in a call or a batch record (line 103) is unchanged.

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
- **The trend.** On the first call of a day, for each repository, Xiu files the previous day's summary from the tokens-saved record: calls per verb and tokens saved. `~/.local/state/ccxiu/moot-days` holds one line per day and repository already filed. A marker append that is refused, including for a link or non-regular entry, is silently skipped.
- **What a memory holds.** One JSON object, `format` 1:

  ```json
  {"format":1,"tool":"ccxiu","version":"…","time":"…","repository":"<root id>","verb":"…","outcome":"…","exit":0,
   "kind":"<refusal kind or null>","languages":["rs"],"files":2,"recovered":0,"ting_told":true,"parse_checked":true,
   "session":"<plain CODETEAM_SESSION or null>"}
  ```

  - The root id is the first 16 hex characters of the SHA-256 of the repository root's absolute path.
  - The CLI kind names are `old_text_not_found`, `old_text_empty`, `old_text_ambiguous`, `old_source_not_found`,
    `symbol_not_found`, `symbol_ambiguous`, `index_behind`, `span_stale`, `stale_hash`, `not_utf8`, `parse_error`,
    `other_folder_index`, `ting_unavailable`, `not_indexed`, `path_exists`, `path_missing`, `path_refused`,
    `kept_record`, `inline_refused`, `cascade_refused`, `import_refused`, `target_refused`, `rewrite_refused`, and
    `other` for a refusal without a more specific kind. Event memories include a kind only when the outcome is refused;
    for other outcomes, including stale and unavailable, `kind` is null.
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

## Zone promises: files

### Test disk

`MemoryDisk` is available to tests and with the `test-support` feature. Hard-linked file names share a file body:
setting its mode or appending bytes through either name is visible through the other. `MemoryDisk` is not `Send`.
Its `rename` replaces an existing empty destination folder when the source is a folder. A file renamed onto a folder,
or a folder renamed onto a nonempty folder, returns `IsADirectory`. A folder cannot be renamed into its own subtree.

`fail_read(path, kind)` makes `read` at the path as given return the supplied `io::ErrorKind`; metadata and
symlink metadata are unaffected. The injected read failure is checked before resolving the path. `create_other(path)`
inserts an `Other` entry: metadata and symlink metadata report `Other` with length 0; without an injected read failure,
reading it returns `InvalidInput`, as does appending to it. `remove_file` removes it; `set_mode` returns `NotFound`.
`other_at_read(path)` makes metadata at the path as given report `Other`, with the entry's length and mode
unchanged. Symlink metadata and `read` are unaffected, so `read` still returns the bytes. A write check passes it,
and `read_current_at_on` then answers `Refused` as `is not a regular file`. The fault stays until the disk is
dropped: `remove_file`, `rename` and `write_new` at the path never clear it.

### Hash

For `hash_bytes` see line 7. `hash_file(path)` hashes the bytes at `path` as they are now, a link followed. Nothing
there, a link whose target is gone included, is `Missing`; a non-regular file is `Refused` as "is not a regular file". Other read failures are `Disk` with action "read". `link_hash` is the hash a caller passes as `old_hash` to delete or move a symlink: see [Paths, links and folders](#paths-links-and-folders), line 107. No prefix is added to file hashes, so a regular file whose bytes
are `link:` and that text has the same hash.

### Reads

`read_current_at(root, path)` gives the bytes of `root` joined with `path` as they are now, or `None` when nothing is
there. A link is followed, and one whose target is gone reads `None`. A `path` that is empty, absolute, names the root
itself or has a `..` part is `Refused`, as in [Paths as given](#paths-links-and-folders) (line 103), and nothing is read. A non-regular file is
`Refused` as "is not a regular file" before it is opened. Other read failures, a folder for one, are `Disk` with action "read", naming `path` as the caller gave it, never the joined
absolute path. It does not check the root or the walls: a caller does that first (line 104).
`read_current_at_on(disk, root, path)` uses the supplied `&dyn Disk` for the same read and checks;
`read_current_at` calls it with `RealDisk`.

`link_text_on(disk, location, named)` returns `Some` of a symlink's text without following it, or `None` when
`location` is not a link. A failure reading the link text is a `Disk` error with action `read`, naming `named`.

`read_within(disk, root, walls, path)` checks the root and walls, resolves the location and reads it there. It returns
`None` when the file is absent or a followed final link is dangling, and otherwise `CurrentFile { bytes, hash }`,
where `hash` is `hash_bytes` of the bytes. A final link whose target leads outside the root is refused. A folder is
`Refused` ("is a folder"). `current_hash_within` takes the same arguments, does not follow the final link, and returns
its `link_hash` for a link, the bytes' hash for a file, or `None` when absent; a folder is refused. Both refuse an
`Other` entry as "is not a regular file" before opening it. Both accept an
inner `..` that stays inside the root and enforce the root and walls as the `_within` writes do.

`Disk` is the public disk interface for these reads, the done-record lookup, the `_within_on` writes and `resolve_path_on`. It covers file and link reads,
metadata, canonicalization, directory operations, file creation and removal, renaming, links, permissions and append.
`append(path, bytes)` creates a missing file or appends to an existing file, returns `io::Result<()>`, and refuses a
final symlink or folder. `RealDisk` opens without following a final link and checks the opened handle for a Windows
reparse point of any kind, a guard for the append alone. An `Other` entry is refused by `RealDisk::append` with `InvalidInput` before opening it.
`DiskEntry` holds an `EntryKind` (`File`, `Dir`, `Symlink` or `Other`), a mode and `len: u64`, the length in bytes
for a `File` entry. The length of other kinds is not promised. `Other` covers entries that are
not regular files, folders or links, such as FIFOs, sockets and devices. `RealDisk` uses the host filesystem;
`MemoryDisk` is an in-memory implementation exposed with the `test-support` feature, which is off by default.

### Writes

Callers pass `root` and `walls`. Files reads no environment: `walls` is the CODETEAM_ZONE_WALLS value the caller passes.

`write_atomic_within_on(disk, root, walls, path, bytes)` and `create_atomic_within_on(disk, root, walls, path, bytes)` take a `&dyn Disk` and return `Result<(), FilesError>`. They use the supplied disk for the same respective operations and checks described below. `write_atomic_within` and `create_atomic_within` call their `_on` forms with `RealDisk`.

For atomicity see [Writing](#writing), line 86. `write_atomic_within` writes the whole file. It replaces or creates the file and keeps an existing file's permissions.
It follows a symlink at the path and writes its target whole, so the link stays a link and the temp sits beside the
target. A missing parent folder is created one folder at a time, inside the root and walls; a folder at the path is
`Refused` ("is a folder"); an `Other` target is `Refused` ("is not a regular file") before opening it. On failure the target is unchanged, no temp is left (except after a kill), and only the
folders the call made are removed.

`create_atomic_within`: only for a path where nothing is. Anything already at the path, by lstat (a file, a folder, or
a symlink, whether live, dangling or pointing out of the root or walls, or an `Other` entry), gives `Exists` (exit 1) and nothing changes.
Missing parent folders are created as for `write_atomic_within`, and a failed call removes only the folders it made.
When the link succeeds but the temp cannot be removed, it returns Ok: the target is whole, and the temp stays under its
`.<name>.xiu-tmp-<pid>-<n>` name.

`delete_file_within`: nothing at the path, a missing parent folder included, gives `Missing`; a folder at the path is
`Refused` ("is a folder"). An `Other` entry can be deleted outside a batch. Line 110 also covers a link to a folder.

For root and wall checks see lines 103–104. Single-file `_within` forms start at the canonical root.
Climbing out with `..` or meeting a dangling link outside gives `Refused` as outside the root.
Unresolved folder links include loops and denied access. When the text stays inside, the reason is
`is under a dangling symlink: <link>`. The link is named as written relative to the root, dropping `.`
(`a/gone` for `a/gone/x.txt` with `a -> d`). A file among the parent folders is `Refused` ("is under a file, not a
folder"), and a ".." after a file or after a folder that does not exist yet is refused as climbing out of its folder.
Folders that do not exist yet are taken as written. An absolute path is accepted under either spelling of the root, as
given or canonical. A location outside the walls, when walls are given, is `Refused` (exit 1) before anything is
written, created or removed. `write_atomic_within`, which follows a link at the path, also refuses a link target outside
the root or the walls, and refuses a dangling link at the path: as outside the root when its text leads outside the
root, else as "is a dangling symlink".
`write_atomic_within` and `create_atomic_within` refuse a missing parent folder that lies outside the walls (a folder
above a wall) before making any folder. `delete_file_within` walls-checks the link's own path. A refusal for a path
outside the root names it relative to the root, or else to the canonical root, when it is absolute under either. `Disk`
(exit 5) is left for a real disk failure.

`check_target` answers exactly as the `_within` form `op` names would before it writes (`Write`
is `write_atomic_within`, `Create` is `create_atomic_within`, `Delete` is `delete_file_within`), and writes, creates and
removes nothing. It gives the same `Refused` with the same path and reason, `Exists` for a Create onto anything at the
path, `Missing` for a Delete of nothing, and `Ok` where the form would write, a missing parent folder inside the walls
included. It answers `Disk` only for a root that cannot be canonicalised, or a link or metadata that cannot be read; a
disk failure during the write itself is the one answer it cannot predict. `check_target_on(disk, root, walls,
path, op)` uses the supplied `&dyn Disk`; `check_target` calls it with `RealDisk`.

`resolve_path_on(disk, root, walls, path, follow)` gives where a `_within` form would act for `path` on the supplied `&dyn Disk`, returning `Result<PathBuf, FilesError>` and writing, creating or removing nothing. `resolve_path` calls it with `RealDisk`. Without `follow`, a symlink at the path answers its own location, as `delete_file_within` and
`check_target`'s `Delete` see it; with `follow` it answers the link's target, which must pass the same checks; a target
that does not resolve (missing, looping or denied) is `Refused` as "is a dangling symlink", or as outside the root when
the link's text leads outside it, and `Disk` on `path` only when the link's text cannot be read. It gives the same
`Refused` as the `_within` forms and `check_target` for a path outside the root (an outward folder link answers outside
the root before anything beyond it, and so does climbing out of the root with ".."), outside the walls, or under a
dangling symlink whose text stays inside the root, and `Disk` on `root` when it cannot be canonicalised. It checks
nothing about what is at the resolved location: a folder or a file among the parents is not refused here;
`check_target` does that.

`check_new_folders` answers whether the parent folders a write to `path` would make lie inside the
walls, and writes nothing. `path` is resolved as a Move destination is (a link at the path is not followed), so a path
outside the root (an outward folder link first), outside the walls, climbing with ".." after a file or a missing folder,
or under a dangling symlink whose text stays inside the root is refused as the `_within` forms refuse it. A root that
cannot be canonicalised is a Disk error on the root. When the shallowest folder to make lies outside the walls, the
answer is `Refused` naming `path`, with check_walls' reason (`outside the zone walls: <folder>`). The answer is Ok when
no folder is missing, when every folder to make lies inside the walls, or when a parent is a file or a symlink (the
write itself refuses that). A parent that cannot be read for another reason is a Disk error naming `path`.
`check_new_folders_on(disk, root, walls, path)` uses the supplied `&dyn Disk`; `check_new_folders` calls it with
`RealDisk`.

`normalise_repo_path` removes current-directory components and refuses empty, absolute, parent-component and
repository-root paths, returning a `PathBuf` or a reason string. `leads_out_reason(path)` formats the reason that a
path leads out of the repository. `plain_path(path, windows)` removes Windows verbatim prefixes from drive and UNC
paths when `windows` is true; other paths are unchanged.

`resolve_repo_path_on` and `resolve_repo_parent_on` take a `&dyn Disk`, a repository and a path string. They return
`Result<(String, PathBuf), String>`: the normalized, slash-separated name and the resolved location, or a reason.
Both canonicalize the repository and refuse paths leading outside it. The former resolves and checks the final path,
including its link target; the latter resolves the parent and leaves the final component unfollowed. Missing paths
can return a location for a later write. On Windows the returned location uses `plain_path`.

`check_walls`: `None` or an empty `walls` means no walls. The first path inside no wall is `Refused`,
reason `outside the zone walls: <path>`. `/` is a separator everywhere, `\` only on Windows.

### Batches

For batch paths and link hashes see lines 103 and 106–110. `old_hash` must match now. Only a write takes
`None`, which requires absence. Pass `link_hash` for a link move or delete. `Write` writes
through a link, with the hash of the target's bytes. Batch apply and planning read a Delete or Move at the link's own
location.
For the batch id see line 91. `already_done` is true when nothing needed changing.

`apply_batch_with_stop_on` first checks every item against the disk, before it writes anything:
- a path whose hash is not `old_hash` is `Stale`;
- a Move or Delete of an absent path is `Stale`, or `Missing` when its `old_hash` is `None`;
- a Move onto an existing path is `Exists`;
- a Write onto a folder is `Refused` with `is a folder`;
- a Write, Delete or Move of an `Other` entry is `Refused` with `is not a regular file` before it is opened;
- a path named twice in the batch is `Refused`.

A disk failure reading an item's old content or checking a Move destination names the item's path or destination as
given, rather than the resolved location.

It then writes the record `.xiu/batches/<batch_id>.json` as `pending` (`.xiu/.gitignore` holds `*`), writes each item
atomically, and sets the record to `done`. The done record is kept as the undo receipt. When an item fails,
`apply_batch_with_stop_on` puts back what the batch wrote, then removes the empty folders the batch made, deepest first, and
drops the record. A folder that already existed, or that is no longer empty, stays. If the put-back fails, the record
stays `pending` and the next recovery restores the files but removes no folders. A repeat of a done batch whose files
are all still at their new hashes writes nothing and gives `already_done: true`. In batch apply and planning the repeat
check reads each recorded file through its symlink, after holding it to the root and walls: a link out of the root or
walls, or a dangling link, is `Refused` before that file is read, and nothing is written; a side recorded as a
link is looked at, never followed, so a dangling one counts as present.
`plan_batch_on` and `apply_batch_with_stop_on` answer a repeat with the caller's items' changes.

`done_changes_on` returns the done record's changes in record order (a
Move as source then destination), or `None` when there is no done record or a file no longer holds what the batch left.
The record is read from `.xiu/batches` held to the root. Every file it names is resolved against the root, then the
walls, before any is read or hashed: a file side through its symlink, a link side at its own location. A path outside
the root or walls, or one through an outward or dangling link, is `Refused` (exit 1), even when an earlier file would
already have answered `None`. Errors name paths relative to `root`.

`undo_batch_on` restores a `done` batch. A file at neither its new hash nor its old hash is `Stale`, and nothing is
touched. A file already at its old hash is skipped, so undo is safe to repeat. An unknown id, or a `pending` batch, is
`Refused`. In the undo forms each file is read through its symlink, after holding it to the root and walls: a link
out of the root or walls, or a dangling link, is `Refused` before anything is touched. Putting a file back still removes
only the link itself. For link restoration see lines 107–111.
The record's `link` field makes the side a link side: lstat finds what is at the path,
and a symlink gives `link_hash` of its own text, taken without following it, so a dangling link counts as present;
a regular file there is `Stale`. A side with no `link` field is hashed by its bytes. Off Unix, an undo that would put
back a link is `Refused` before any step.

`recover_on` undoes every `pending` record left by a kill. It removes the `.<name>.xiu-tmp-*` files beside every
path a record names, deletes the record, and returns `Recovered { batch_id, action: Undone, files }`. In the recovery
forms every sweep location is resolved against the root and walls before any of that record's temps is removed; a
refusal there stops recovery and keeps the record. A file at neither side is `Refused`, and that batch's record is
kept. A record that does not parse, or whose write or delete names a destination, is refused as unreadable (`Refused`,
exit 1, record kept); only a move may name a destination. No batch function recovers first.

Recovery stops at the first record it cannot recover. The report (`recover_on` and `plan_recovery_on`) lists
the records undone (or planned) before the stop, and `stopped` holds the stop: `Refused` or `Missing` (exit 1), or
`Disk` (exit 5). Its path is relative to the root, and a refusal names the record. A pending record that does not parse
stops recovery before anything is undone, because every record is parsed first.

For kept records see lines 120–124. Every path must resolve inside the root. Recovery skips the whole record,
including its temps. `RecoveryReport.kept` lists kept records in the order of their
record file names (`BATCHID.json`, sorted); within a record, its outside paths in the order its files list them.
`Kept.sides` lists every side of the kept record, the sides inside the walls included, in the order the record's files
list them: one `KeptSide` per write and delete, and two per move (`MoveSource`, then `MoveDestination`). Each side has
its root-relative `path`, `link` (true when the record file names a link; a move's destination inherits it) and `op`.
`KeptOp` serialises in snake_case: `delete`, `move_source`, `move_destination`, `write`. `Kept::with_sides`, which recovery uses, and `RecoveryReport::new` build the values field for
field, so a caller outside the crate can make them, for instance in a test. `Kept::new` builds a
`Kept` for a test, with empty `sides`.
Recovery goes on to the next record. A record with a path outside the root, or an unreadable record, is `Refused`,
not kept.
`kept` is empty without walls. Off Unix, a link record that is not kept is planned before any
record is recovered, so its refusal stops recovery first, and `kept` is filled before that stop.

Every `plan_*` function returns the same answer as its writing twin and writes nothing. `plan_batch_on` returns the
answer `apply_batch_with_stop_on` would give, refusals included; a dry run refuses what the real run refuses.

The batch apply and plan forms, `apply_batch_with_stop_on` and `plan_batch_on`, resolve every item path (and the file a symlink
at a written path reaches), and check every Move destination at its own location, never followed, against the root and
walls before any record or file is read, so a batch refused there writes nothing and leaves no record. Anything already
at a destination, a symlink included, is `Exists`. `apply_batch_with_stop_on` and `plan_batch_on` also refuse, before any
record is written, a folder a Write or Move would make above the walls, and a path under a file (`is under a file, not a
folder`), with the same path and reason. For link moves and deletes see lines 109–110. The undo and recovery forms check
every file a record names, and read each file side through its symlink held to the root and walls (a link out of either,
or a dangling link, is `Refused`), before touching any, and check every side for any folder it would make above the
walls and for a file among its parents. One refusal refuses the whole undo, or stops recovery at that record, with
nothing of it changed. A side recorded as a link is checked at its own location only.
Recovery checks every sweep location, including the file a symlink at a recorded path resolves to, before removing any
temp; a missing file, or a link left dangling by the undo itself, is swept at its own location only, and so is a record
entry that is a link. A recorded path that is a dangling link before the undo, and is not recorded as a link, is
`Refused` by the undo, before any sweep.

`.xiu` rule: Xiu's own bookkeeping under `.xiu/` (batch records and `.xiu/.gitignore`) is held to the repository root,
not to the zone walls. A path the caller names is never exempt. In the batch, undo and recovery forms, `.xiu` and `.xiu/batches` must
resolve inside the root for every write, read and delete of a record. A `.xiu` symlink out of the root, or a dangling
one, refuses the batch, undo, plan or recovery (exit 1), and nothing is created, read or restored from outside. A
record file that is itself a symlink is refused, never followed, and stops recovery before anything is undone.

Error paths: every path in an error that a batch, undo or recovery function returns, that a report's `stopped` holds,
or that `done_changes_on` returns is relative to
`root`, written with `/` separators on every platform, including `Disk`, an item that fails while writing, and a record
that is unknown or does not parse (`.xiu/batches/<id>.json`). A record refused for its content (bad hex, a stray
destination) names the path of the file entry in it. A path outside `root` is given as it is.

Invalid batch paths and move destinations (line 103) are refused as given before any read or write.
No record is made. `.` components elsewhere are accepted. Undo and recovery leave an invalid record unchanged.

In record JSON, `old_content` is lowercase hex. `null` means absent. A move's
record holds its source side (`new_hash` null). Only a move's record holds a `destination`. `link` is the link's target
text as `read_link` gives it. It appears only for a Delete or Move of a symlink, where `old_content` is null, `old_hash`
is `link_hash` of `link`, and `new_hash` is null. It is left out when absent, and a record without it reads as not a
link. A link on a write, a link with `old_content`, or an empty link makes the record unreadable.

`plan_batch_on(disk, root, walls, canonical, items)`, `apply_batch_with_stop_on(disk, root, walls, canonical,
items, stop)` and `done_changes_on(disk, root, walls, batch_id)` use the supplied `&dyn Disk`.

`plan_undo_on(disk, root, walls, batch_id)` and `undo_batch_on(disk, root, walls, batch_id)` use the supplied
`&dyn Disk` and return `Result<BatchOutcome, FilesError>`. `plan_recovery_on(disk, root, walls)` and
`recover_on(disk, root, walls)` use the supplied disk and return `RecoveryReport`. Their error paths are relative to
`root` as described above.

`apply_batch_with_stop_on(disk, root, walls, canonical, items, stop)` accepts `stop: Option<&dyn StopHook>`. After each
successful item, before marking the record done, it calls a supplied hook's `after_item(done)` with a count starting at
one. A completed repeat makes no hook calls. `None` supplies no hook. Files does not read `XIU_TEST_STOP_AFTER` or
exit the process; a caller can supply its own hook to interrupt a batch, leaving the record pending for recovery.

### Line endings

`Eol` serialises as "lf" / "crlf"; `as_str()` gives the same. `detect_eol` reads the first line break, and gives `Lf`
when there is none. `to_eol` turns every CRLF and LF into `eol` and leaves a lone CR alone.

For matching (line 97): convert the old and new text with `to_eol(text, detect_eol(file_text))`, then match
exactly.

### Errors

`FilesError::exists(path)` builds `Exists { path, folder: false }`; `FilesError::exists_folder(path)` builds
`Exists { path, folder: true }` for a folder at a Create or batch Move destination (a symlink to a folder is not one).
Display is "PATH already exists" when `folder` is false and "PATH already exists as a folder" when it is true.

`FilesError::Refused` is `Refused { path, reason, why }`. `why` is a `RefusedWhy`, which says what refused the
call so a caller never reads the reason text:
- `OutsideRoot`: a path outside the repository root. Its reason starts with `outside the repository root: `,
  followed by the path relative to the root, or else to the canonical root, when it is absolute under it, else as
  given; either way with "/" separators and "." parts dropped unless the path climbs or is absolute (on Windows an
  absolute path outside the root keeps its "\" separators).
- `OutsideWalls`: a path inside the root but outside the walls.
  A path that escapes through a link is `OutsideRoot` or `OutsideWalls`, by where it lands.
- `Link`: a dangling symlink, final or on the way.
- `NotRegularFile`: an `Other` entry where a regular file is needed (`is not a regular file`).
- `RecordPath`: a batch item path or recorded path that is absolute, has `..` or names no file.
- `Record`: a batch record that is unknown, `pending` where `done` is needed, or does not parse, and a held record
  path that names no record or is a symlink.
- `OffUnix`: off Unix, a batch that deletes or moves a link, or an undo or recovery that would put back a link.
- `Other`: any other refusal, such as a batch path that is not UTF-8, a single caller path (write, edit-file or
  `read_current_at`, not a batch item) that is empty, absolute, the root, has no file name or climbs with `..`, a path under a file, or a recovered side at neither of its hashes.

`FilesError::is_outside_root` is true for a `Refused` whose `why` is `OutsideRoot`, and false for every other
error.

For these files path checks on Windows, a rooted path with no drive takes the root's drive before it is judged against the root and walls. In an outside-root reason it is then shown like an absolute path: relative to the root or canonical root when under it, otherwise as the full path with its drive and `\` separators. The `Refused` path field retains the caller's spelling.

`FilesError::refused(path, reason)` builds `Refused { path, reason, why: Other }`; `FilesError::refused_as(path, reason, why)` builds it with the given `why`, and files uses it for every refusal it makes. Display is unchanged: `PATH: reason`.

`Disk` means the disk or file system failed (cli exit 5). `Exists` maps to exit 1. `Missing` is exit 1, refused, with
the path in the reason (its Display names the path). `Stale` is a file whose hash is not the one given (exit 4); `None`
means absent. `Refused` is a call refused (exit 1). This includes a path outside the root or the walls, a dangling
symlink (but a dangling link that a batch deletes or moves counts as present), a link out of the root or walls read
by a repeat or undo, and a batch path or recorded path that is absolute, has `..`, or names no file. Off Unix, it also
covers a batch that deletes or moves a link, and an undo or recovery that would put back a link. A refused batch, undo
or record is left unchanged, and records recovery undid before the refusal stay undone and are listed in the report.

## Zone promises: edits

`join_notes(notes: impl IntoIterator<Item = String>) -> Option<String>` joins notes in iteration order with `; `
between them, or returns `None` for an empty iterator.

The Ting arguments of `parse_gate`, `plan_write`, `plan_edit_file`, `plan_resolved_edit_symbol_on`,
`resolve_edit_symbol`, `resolve_symbol`, `tell_ting` and `apply_within_on` take `&dyn ting::Ting`.

### Answer field types

`Outcome` serializes in lowercase (see [Answer](#answer), line 33). `Unavailable` is never produced by `edit-file` or `write`.

`Eol` is the files crate's type; edits does not re-export it. `FileEntry.eol` has that type, and it serializes in lowercase (`lf`, `crlf`).

`LinesChanged` serializes as `[first, last]`, or `[]` for `None`. Lines are 1-based and inclusive. Its `Default` is `None`.

`line_span` gives the lines of `new_text` that the byte span `[start, end)` touches. An empty span names the line it sits on. Both ends
are clamped to the text. An empty text gives `LinesChanged(None)`.

`FileEntry` is one file's entry in the answer's `files` (the answer itself is cli's). Every key is always in the JSON; `None` is null.
The type does not force `new_hash` to be set; `plan_edit_file`, `plan_write` and the symbol-edit planners set it in the entry
they plan.

### Requests

`BaseHash` reads from and writes to one plain string: `"absent"` is `Absent`, any other string is `Hash`.

All three requests deserialize only. `base_hash` defaults to `None`, `dry_run` and `replace_all` to false.
Both `edit-file` and `edit` reject `absent` on input with a message that it is only for `write` (exit 2).

### The hash guard

`Stale` answers with exit 4 and `Refused` with exit 1.

The guard treats a hash as opaque text, without checking that it is hex. `current_hash` is `None` when the
file is missing. The decisions are:

| `base_hash` | File | Decision |
|---|---|---|
| none | any | proceed |
| matching hash | exists | proceed |
| differing hash | exists | stale (4) |
| hash | missing | stale (4) |
| `absent` | missing | proceed |
| `absent` | exists | refused (1) |

Each refusal or stale decision carries a one-sentence reason.

### Reading, planning and applying a file change

`plan_edit_file` and `plan_write` work out the change on the bytes `files::read_current_at` returned (`current`) and write nothing. `path` is the
repo-relative path as the answer names it. They check the hash guard first, then follow [Writing](#writing), lines 97–98.
`plan_edit_file` refuses a missing or non-UTF-8 file. `plan_write` over a non-UTF-8 file or a file with no line break
writes the content as given. Both put text in the file's own line ending and parse-check the new bytes, including on dry
runs. When the check was not run, its note goes in `PlannedWrite.note`.

`PlannedWrite` is a change worked out and not yet written: the `FileEntry` for the file, the whole new bytes, whether the write must
create the file (`write` with base_hash `absent`), and the parse check's note when the check was not run. `old_chars`
is the file's character count before the change (UTF-8, each invalid sequence counted as one character), 0 when it did
not exist. It is the tokens-saved baseline.

`FileRefusal` explains why a plan wrote nothing: `outcome` is `Refused` (exit 1) or `Stale` (exit 4), `reason` is the one-sentence reason, and `cause` is a `RefusalCause`. `FileRefusal::caused(cause, outcome, reason)` keeps the supplied cause, outcome and reason. `FileRefusal::new(outcome, reason)` keeps both arguments and derives the cause from the outcome; its `Default` has outcome `Refused`, an empty reason and cause `PathRefused`.

`EditSymbolRefusal::answer(outcome, reason, candidates)` makes an `Answer` with those values and a cause derived from the outcome. `EditSymbolRefusal::caused(cause, outcome, reason, candidates)` keeps the supplied cause as well. For both outcome-derived constructors, `Stale` gives `StaleHash`, `Unavailable` gives `TingUnavailable`, and every other outcome gives `PathRefused`. Converting a `FileRefusal` into an `EditSymbolRefusal` preserves its cause, outcome and reason and gives it an empty candidate list.

`RefusalCause` is a public enum with variants `OldTextNotFound`, `OldTextEmpty`, `OldTextAmbiguous`, `OldSourceNotFound`, `SymbolNotFound`, `SymbolAmbiguous`, `IndexBehind`, `SpanStale`, `StaleHash`, `FileExists`, `FileMissing`, `NotUtf8`, `ParseError`, `OtherFolderIndex`, `TingUnavailable`, `NotIndexed` and `PathRefused`. It implements `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`. The planners select causes from the typed refusal, not its reason text: the text, source and symbol failures use their corresponding variants; an invalid or mismatched span is `SpanStale`, a stale base hash is `StaleHash`, an existing file refused by the guard is `FileExists`, and a files path refusal is `PathRefused`. A missing symbol file is `FileMissing`; a mismatch with Ting's hash or an index-behind answer is `IndexBehind`. A parse failure is `ParseError`, Ting's outside-repository error is `OtherFolderIndex`, Ting's not-indexed A1 answer is `NotIndexed` (fieldless;
the file is named in the reason), and other errors resolving a symbol through Ting are `TingUnavailable`.
`resolve_symbol` maps `SymbolAnswer::NotIndexed` to `Unavailable` with reason `<file> is not in Ting's index` and an
empty candidate list.

`apply_within_on(disk, repo, walls, target, plan, ting)` writes the whole plan under the caller's root and walls using the supplied `&dyn files::Disk`, then tells Ting (line 99). It uses `files::create_atomic_within_on` when the plan creates a file and `files::write_atomic_within_on` otherwise. The cli supplies `files::RealDisk`.
For write and create checks see [Zone promises: files](#zone-promises-files). Even a create gives `Refused`
when the link itself lies outside. A failed write returns the files error without telling Ting. A failure to
tell Ting never fails the write: the write stands, the outcome is written, `ting_told` is false and `note` says why.

After a good write, `note` joins the plan's parse-check note and the note on telling Ting (`None` when
there is neither). `ting_told` is whether Ting took the change.

`tell_ting` tells Ting that `paths` (relative to `repo`) changed, in one A4 call. `None`: Ting took every change, or `paths` is
empty (then Ting is not asked). `Some(note)`: Ting was not told, and the note says why: part A not answered, Ting's
error, or each refused path as "Ting refused <path>: <reason>" joined by "; ". `apply_within_on` calls it with its one path.
A failure to tell Ting never fails a write.

What the planners and `apply_within_on` ask of Ting: whether it answers a part, the place and source of one symbol (A1), the
parse check, and the notice that files changed. `symbol` is required: every client implements it.
`edit` answers unavailable when the client's `symbol` returns `Err(TingError::NotAvailable)`. The program passes
`ting::LiveTing`; tests can pass a `ting::Ting` implementation such as `ting::FakeTing`.

### String edit

`EmptyOldString`, `NotFound` and `Ambiguous` (with count) display the one-sentence reason of a refused answer (exit 1).

Planning a string edit gives the whole new text and the lines of it that changed.

It replaces the exact, non-overlapping occurrences of `old_string` in `text`. `text` must be in one line-ending form.
It does no I/O.

### Symbol edit

`EmptyOldString`, `NotFound` and `Ambiguous` (with count) display the one-sentence reason of a refused answer. The cli maps `OldSourceNotFound` to exit 1 (refused)
and `SpanOutsideText` and `SpanMismatch` to exit 4 (stale).

`plan_symbol_edit` replaces `text[start_byte..end_byte]` with `new_source`; every byte outside is unchanged. `text` is the on-disk text. The
offsets and the 1-based `start_line` are Ting's over it, unconverted (CRLF is two bytes). `old_source` and `new_source`
are in the file's own line endings. A symbol edit covers A1's bytes only: text on A1's first line before
`start_byte` (TypeScript's `export`, a Rust `pub`) is not part of `old_source` and stays as written. Refused when the span is outside the text (`SpanOutsideText`), is not on character
boundaries or does not start on `start_line` (`SpanMismatch`), or its text differs from `old_source`
(`OldSourceNotFound`). It does no I/O.

`resolve_edit_symbol` asks Ting for the symbol (A1) without reading its file. It returns a `ResolvedEdit` whose
`path()` gives the symbol's file path. A caller can use that path to check kept records before planning.
`plan_resolved_edit_symbol_on(disk, repo, walls, request, resolved, ting)` first resolves the symbol's file through `files::resolve_path_on` with `follow` true, then reads it through `files::read_within`, both on the supplied `&dyn files::Disk`, and plans the splice. The cli supplies `files::RealDisk`. The planner checks `base_hash` and then Ting's hash against the file, and plans the splice in the file's own line endings, parse-checked. It writes nothing; `apply_within_on` writes.

A path refusal, including a folder at the symbol path or a dangling link, is an `Answer` with outcome refused (exit 1) and cause `PathRefused`; other files errors are `Disk`. A folder is refused as `is a folder` and a dangling link as `is a dangling symlink`. A disk read error names the repository-relative symbol path.
After the caller's hash check, a missing file or a mismatch with Ting's hash is stale; non-UTF-8 text is refused.
The parse check's line is 1-based and its column is counted from 0 in UTF-16 units.

Ting's A1 answers map as follows: an ambiguous name is refused with a count and candidates in Ting's order, including
duplicate ids; not found is refused with Ting's message; an index behind the file is stale; `OutsideRepo` is refused;
other Ting errors are unavailable. Candidates have `id`, `file` and `start_line`.

Why a symbol-edit planner wrote nothing. `Answer`: `outcome` is `Refused` (exit 1), `Stale` (exit 4) or `Unavailable`
(exit 3), `reason` is the one-sentence reason, and `candidates` lists the symbols a name matched when it matched more
than one (else it is empty). `Disk`: the file could not be read (exit 5). A `Candidate` is one matched symbol with where
it starts; it has no `Display`. The cli renders it as in line 40.

## Zone promises: refactor

All operations are pure. There is no I/O. refactor depends on ting for its data types only (Ting's answers, such as
`ImportLine`, `InlineVerdict`, `InlineParam`, `RefusalReason` and `PlaceKind`) and never calls Ting. The
caller passes Ting's answers as data.
Line numbers are 1-based and inclusive.

### Rename

The caller maps Ting's B1 file, line and column to `[start_byte, end_byte)` in the exact file bytes.
`TestName` is a test function's name carrying the symbol's name as a word. A word in a test name is bounded by `_` or by the name's start or end, whatever the language: `get` is a word in `test_get_works` but not in `test_getter`, and `Get` is not a word in `test_GetUser`.

`rewrite_file` renames `old_name` to `new_name` at every verified place and at every `TestName` place, verified or not. Unverified places of any other kind are left untouched and returned in `unverified`, each as Ting gives it: Xiu does not check that its span holds the name, so a place Ting puts at the enclosing symbol's start is listed there. It refuses, changing nothing, the first place that is empty, outside the file or overlapping another; a verified definition, use or import whose text is not `old_name` as a whole identifier; and a test name without `old_name` as a whole word. Exact duplicate places count once. Two places on the same span that differ in kind or verified overlap and are refused, the reason naming the span and both places' kind and verified. Spans that only touch do not overlap.

Every byte outside the changed spans stays as it was, line endings included. Changed input lines are unique and
ascending. Untouched places are ordered by start byte. A refusal gives the place, its starting line and why.
`rewrite_plan` gives one rewrite per file in input order, or the first file's refusal with its path and no rewrite.

`rewrite_file(content, old_name, new_name, places, language)` takes the file's language as "A file's language"
names it. `rewrite_plan(files, old_name, new_name)` takes it in each `FilePlaces.language`; cli's rename passes
it. "A whole identifier" uses the identifier bytes of "Symbol lines" for that language, so in
`typescript`, `tsx`, `javascript` and `jsx` a `$` is part of a name: renaming `x` leaves `$x` alone, and `$x` is itself a whole name that renames like any other. A verified place naming only the `x` inside `$x` is refused, since it is not a whole identifier. A test name's word keeps the `TestName` rule above.

### Delete

`decide_delete` refuses when `from_outside`; when `reached` is true with no caller listed; when `reached` is false with a caller listed; and when any caller is not a `Test` (it names the first such caller as `<id> at <file>:<line>`). When only `Test` callers remain, it refuses unless `allow_test_callers`. Not reached and no callers: `Allowed`. The refusal sentence names the cause.

The caller supplies `reachable` (B2) and `orphaned_by` (B3). `Off` deletes the root only; `Preview` reports the B3 chain and removes nothing; `Apply` removes the chain one member at a time.

For `delete_cascade`, the root must pass `decide_delete` on its B2 answer first, in every mode. The chain starts with the root; B3 is asked again with the chain so far until a round adds no new id. `Apply` asks B2 again for each member after the root and stops at the first one `decide_delete` refuses. `remove` is called once per symbol removed. A `remove` error is returned at once; members already removed stay removed.

The outcomes are as follows. `Refused`, the root failed `decide_delete`, nothing removed. `Previewed`, the chain in discovery order, root first; it may include a member that `Apply` would stop at. `Removed`, the ids removed in order (`Off`, or an `Apply` that removed the whole chain). `Stopped`, `Apply` stopped at member `at` that B2 still reports reached; `removed` stay removed and `at` was not removed. `Stopped` is a reported outcome, not a refusal; the exit code is the cli's to map.

`remove_symbol_lines(content, start_line, end_line, name, dollar)` removes lines `start_line..=end_line`, each with its own line ending (LF or CRLF), and keeps every other byte. Its `dollar` boolean is true when the file's language is `typescript`, `tsx`, `javascript` or `jsx`, so `$` counts as part of an identifier, and false otherwise; `cut_symbol` selects it from the file's language. A last line with no final newline is a line. Refuses, changing nothing, on `end_line < start_line`, on a range outside the file, and when `name` is not a whole identifier somewhere in the range. A byte of 0x80 or more counts as part of an identifier. It returns a `RemovedSymbol` with the removed range, the resulting `content` and `offset`: the raw byte offset in `content` where the removed lines were. The offset counts the original bytes before the removed lines, not bytes in a lossy UTF-8 rendering.
`EmptyRange`, `OutsideFile` (start at 0 or end past the last line) and `NameNotInRange` each display one sentence:
- `EmptyRange`: "lines S to E are no range: the last line comes before the first";
- `OutsideFile`: "lines S to E are outside the file, which has N lines";
- `NameNotInRange`: "`NAME` is not on lines S to E".

`shift_members(members, member, first)` gives the other members' places after `member`'s lines from `first` to its
`end_line` are removed. Every member in the same file that starts after `member`'s `end_line` moves up by
`end_line - first + 1` lines. A member overlapping the removed lines gets `start_line` 0. Members in other files,
and `member` itself, are unchanged.

### Symbol lines

`symbol_lines` gives a symbol's lines from its file's text, its A1 first and last lines and the file's language (see
"A file's language" in "Zone promises: cli"), or refuses, naming the line and why. A1 leaves out the lines above a
symbol that belong to it. Read upward from the line above A1's first line, these form its run:
- **Rust:** a whole-line outer attribute line (its code, comment left out, is one or more whole outer attributes,
  each starting with `#[` and ending with the `]` that closes it, as in `#[a] #[b]`) or a `///` doc line. A line
  holding an attribute and any other code is code. A `////` line is a plain comment.
- **Python:** a whole-line decorator (`@`).
- **Swift:** a whole-line attribute (its code is one or more attributes, each `@name` with an optional
  `(...)` that closes on the line, as in `@available(iOS 15, *) @MainActor`) or a `///` doc line.
- **TypeScript and TSX** (`typescript`, `tsx`): a whole-line decorator (`@name` with an optional `(...)` that
  closes on the line), or a `/** */` doc block whose `*/` ends the line directly above the run or A1, read upward
  to its `/**`.
- **Go:** the `//` comment lines directly above, with no blank line between (Go's doc comment, `//go:` directives
  included).

For Swift, TypeScript, TSX and Go:
- **Swift `////`:** a `////` line is a plain comment, as in Rust.
- **Attributes and decorators on A1's first line:** a Swift attribute before A1's start on its first line
  (`@objc public func f`) goes with the symbol, as a Rust attribute does.
- **Decorator names:** a TypeScript decorator may have a dotted name, and several may share a line
  (`@a.b() @c`).
- **Doc blocks:** a TypeScript doc block opens with `/**` not followed by `/`; `/**/` is a closed plain comment.
- **Literals:**
  - TypeScript and TSX: `'...'`, `"..."` and `` `...` `` templates. Regex literals and TSX text are not read;
    that cost is accepted.
  - Swift: `"..."` and `"""..."""`.
  - Go: `"..."`, `'...'` and `` `...` `` raw strings.
- **Block comments over several lines:** a nearest code line that ends a `/* */` written over several lines is
  refused as `BlockComment`, as in Rust.
- **Identifier bytes:** in every language, ASCII letters, digits, `_` and any byte of 0x80 or more; in `typescript`,
  `tsx`, `javascript` and `jsx` also `$`, so `export function $x` reads `export` as a modifier.
- **Swift nested comments:** Swift block comments nest, after A1's end as above it, so a nested trailing
  `/* a /* b */ c */` is a comment.
- **Trailing `//` comments:** a `//` comment after code is left out when a line is read, so the Go line
  `) // end` is a lone `)`.
- **Possible string tails:** a run line or skipped comment line that may be the tail of a string written over several
  lines is refused as `Unreadable` at that line, since the reader cannot tell. In Go and TypeScript, that is
  a line holding an odd number of backticks; in Swift, an odd number of `"""`. In Go this includes a skipped
  closed `/* */` comment line, not just `//` lines.
- **Any other language:** no run.

Each line is read after its indentation. The symbol's lines run from the run's first line, or A1's first line when
there is no run, to A1's last line. An attribute or decorator on A1's first line itself (`#[inline] fn f() {}`) is
part of A1's lines, not of the run. In every language, any line A1's span already covers is the symbol's,
whatever it holds, comment lines included: when Ting's A1 starts at a Swift attribute or a TypeScript decorator,
those lines are cut with the symbol, and the run and annotation rules below apply only above A1's first line.
Delete removes whole lines. Text on A1's first line before its start goes with the symbol when it holds only
words, `(`, `)` and spaces (modifiers such as `export`, `pub(crate)`, `public static`, `async`). `symbol_lines`
refuses, naming the line, `other code shares the symbol's line`, when that text holds anything else (`const x = 1;
function b() {}`), and when A1's last line holds code after A1's end other than a comment. In Rust, whole outer
attributes may come first in that leading text (`#[inline] pub fn f`), then modifiers. In every language except
`python`, `ruby`, `r`, `yaml` and `properties` (whose comment is `#`, as for trailing comments below), a `/* */` block comment that opens and closes in that leading text counts as part of it (`#[a] /* c */ pub fn f`). Whitespace means any
whitespace, tabs included. After A1's end, a comment is read as for the language: Rust and Python by their
comment rules; in any other language, the trailing text is a comment only when it starts, after whitespace, with
`//`, or a `/*` that closes on the line with nothing after it; in `ruby`, `r`, `yaml` and `properties`, whose line
comment is `#`, a trailing text starting with `#` is a comment too. In every other language `#` is not read as a
comment, since it can start code (a TypeScript private field `#x = 1`). For `--cascade`, cli reads each member's A1 by
id before cutting it, so each member is checked the same way. A1's start and end on their lines are byte
offsets in the raw file (`start_byte` less the first byte of its line), not UTF-16 columns. The refusal names the
line that shares code: A1's first line, or its last when only that one does, and the first when both do. A
member whose A1 is not found or ambiguous is refused (exit 1), placed at the member's file. A stale A1 is exit 4. Above A1's first line,
comment lines are never part of a symbol's lines: they are only skipped to find the nearest code line, so a
comment above that belongs to the item before stays.

Above the run, or above A1's first line when there is no run, the nearest code line is found. Blank lines and plain
comment lines are skipped to find it: in Rust, `//` lines other than `///` and lines whose only code is a `/* */`
that closes on the line, including nested block comments that close on that line; in Python, `#` lines; in Swift, TypeScript, TSX and Go, `//` lines (other than a Swift `///` or a Go doc line, which
are the run) and lines whose only code is a `/* */` that closes on the line; in any other language, blank lines only.
A Go `//` line parted from the symbol's run by a blank line is skipped like a plain comment and stays in the file.
A comment after code (`//` or
a `/* */` closing on the line in Rust, `#` in Python) is left out when the line is read. Rust raw and raw byte
strings are read as literals, so a backslash does not escape their closing quote and a following comment is left out.
`symbol_lines` refuses when that line:
- starts with `#[` or `///` (Rust), `@` (Python, Swift, TypeScript, TSX) or `///` (Swift), or ends a `/** */` block
  (TypeScript, TSX): an attribute, decorator or doc line parted from the symbol by a blank line; or an attribute, decorator or doc line parted from the symbol, or an
  attributed item on one line (`#[derive(Clone)] struct A;`);
- in every language, ends with a `)` or `]` that closes a bracket the line does not open: the last line of an
  attribute, decorator or annotation written over several lines. An attribute's last line ends with `]` and a
  decorator's or annotation's with `)` or `]`, never with `}` or `;`, so a line closing an earlier item (`}`, `];`,
  `});`) is not refused. This also refuses the last line of an ordinary statement or block over several lines, in
  Python and in other languages; that cost is accepted. In Go, a line whose only code is `)` ends an `import`,
  `const`, `var` or `type` group and is not refused;
- in Rust, ends a `/** */` or `/*! */` doc block, or a block comment over several lines, which may hide an attribute;
- in any language other than Rust, Python, Swift, TypeScript, TSX and Go, starts with `@`, `#[` or `[`: an
  annotation or attribute Xiu does not read yet.

Where it cannot tell, it refuses. The nearest code line is refused when, read alone, it holds a literal that does not
close on it, whatever the line ends with: such a line is most often the tail of a literal opened above, so its code
and its comments cannot be told apart (`b"] // note`, the last line of `#[doc = "a` ... `b"] // note`). This also
refuses a symbol right under a string over several lines; that cost is accepted.

`symbol_lines(content, start_line, end_line, start_col, end_col, language)` takes the file's raw bytes as
`content` and A1's start and end as raw-byte columns, and decodes inside, so invalid UTF-8 earlier on a line
cannot move A1. cli's inline passes the raw definition bytes. The public `lossy_column(bytes, raw)` clamps `raw` to
the length of `bytes` and returns the byte length of that prefix decoded with invalid UTF-8 replaced. `symbol_lines`
uses it on each raw line; cli's delete uses it for the removed range's offset. `symbol_lines` takes `language` as
"A file's language" names it: `rust`, `python` or any other name. It returns a `SymbolLineRange` (`start_line`, `end_line`, 1-based and inclusive) or a
`SymbolLinesRefusal`. Each refusal kind displays one sentence, and each but `OutsideFile` names the line it refused:
- `PartedRun`: an attribute, decorator or doc line parted from the symbol, or an attributed item on one line;
- `MultiLineAttribute`: the last line of an attribute or decorator over several lines (a `)` or `]` closing a bracket
  the line does not open);
- `BlockComment`: in Rust, a doc block or a block comment over several lines; in Swift, TypeScript, TSX and Go, a
  nearest code line ending a block comment over several lines;
- `Unreadable`: a literal that does not close on the line, or a possible string tail in a run or skipped comment line
  as described above;
- `Annotation`: in languages other than Rust, Python, Swift, TypeScript, TSX and Go, a line starting with `@`, `#[` or `[`;
- `OtherCode { line }`: other code shares the symbol's first or last line (see above), naming that line;
- `OutsideFile`: A1's lines are not in the text (`start_line` 0, `end_line` before `start_line` or past the last
  line). It carries `start_line`, `end_line` and the text's `line_count`.

`start_col` and `end_col` are byte offsets within their lines, `end_col` exclusive; a column past its line's end
means the line's end. `byte_column(content, line, byte)` (public) turns a file byte offset into that line-relative
column; cli uses it to turn A1's `start_byte` and `end_byte` into columns.

A refusal's `line()` gives the line it names: `Some` for each kind but `OutsideFile`, which gives `None`. Its
`reason()` gives its sentence without the line. It displays as `line N: ` followed by `reason()`, or `reason()` alone
for `OutsideFile`. `placed(path)` gives `path:line: reason` when `line()` is `Some`, or `path: reason` when it is `None`; it uses `reason()`, not the display.

`after_outer_attributes(line)` gives a Rust line's text after the outer attributes it starts with: each `#[` ... `]`
that closes on the line, with the literals in it read as literals, and the whitespace after it. When one does not
close on the line, it gives the text from that attribute's `#[` on. Leading whitespace is skipped first.

### Plan a move

`plan_move(input, refs)` plans a move from text the cli has already read. It takes Ting's answers, the contents of
every file the move touches and each file's line separator; a file it creates takes the source file's separator.
It returns the whole new text of every file it changes, as `MoveWrite`s in path order, or a refusal. A refusal
says `Refused` or `Unavailable`, its kind (`TargetRefused`, `ImportRefused` or none) and its reason; a refused
symbol range reads `file:line: reason`. It reads nothing from disk and writes nothing: the cli keeps the reads,
hashes, character counts and the batch. What it refuses and writes is as in "Move" under "Zone promises: cli".
For supplied Go and Swift module answers, a missing module path is refused before writes are planned. Swift moves
also check private dependencies and use verified reference evidence when reconciling imports.

`plan_move_swift(input, refs, dependencies)` accepts separate B1 answers for dependencies, apart from `refs` for the
moved symbol. It returns `Unavailable` for a non-Swift language. For a private or fileprivate member candidate, an
exact-use match with unambiguous verified use and verified distinct definition evidence can establish that the use
is not that candidate; missing or insufficient evidence does not. `plan_move` passes no dependency answers. This
planner interface does not itself establish live support.

`has_swift_whole_name(text, name) -> bool` finds an unqualified whole Swift identifier in the supplied text. It
recognizes names at closed and half-open range endpoints, and excludes longer identifiers, member access, literal
text and comments. `has_swift_name_token(text, name) -> bool` checks for an exact Swift token, including dotted
member names, bare names and range endpoints; a substring of a longer token does not match. Unlike the whole-name
helper it includes members. cli uses the token matcher for Swift dependency candidate selection. The Swift move
planner treats an unqualified range endpoint as a dependency, accounting for local shadowing, and refuses an
inaccessible private dependency.

`plan_move_ts(input, refs, options)` is the supplied-answer planner for `typescript` and `tsx`; another language
returns `Unavailable`. It requires distinct source and target files, matching references, source and target symbol
answers, and module, existing-file content, import and line-separator answers for source, target and importers.
Verified use and import places must name supplied importers. An import rewrite refusal names the file and has kind
`ImportRefused`. `MoveRefusal.policy` identifies the first disabled TypeScript policy as `TsPolicy::ReExport`,
`Alias` or `TypeImport`, in that order; other refusals carry `None`. Kind and diagnostic reason remain available.
It returns planned writes, not disk changes; this interface does not itself enable live support.

`TsOptions` supplies `read_config`, a function from a config path to either no config, an error, or the optional
`extends`, `moduleResolution` and `module` strings; it also has `allow_aliases`, `allow_reexports` and
`allow_type_imports` switches. `TsOptions::default()` enables all three and its `read_config` returns `Ok(None)`
for every path. This models a supplied case with no project config. Live moves require an explicit reader (see
[TypeScript move policies](#typescript-move-policies)). For each importer the planner searches upward for
`tsconfig.json`, follows relative `extends` paths, and refuses unreadable, non-relative, root-escaping or cyclic
inheritance. The import spelling and mixed-style rules are in `SPEC-ting-xiu.md`, Part C.

### Place span

`byte_column(content, line, byte)` gives the raw-byte offset within a 1-based line for an absolute byte offset.
Lines are split after `\n`; line 0 is treated as line 1, and a line beyond the content starts at the content's
length. The subtraction saturates at zero, and an absolute offset that cannot fit in `usize` is treated as
`usize::MAX`. `plan_move` uses this for A1's start and end columns.

`place_span(content, line, col, end_col)` gives the byte span, from the start of `content`, of a Ting place (B1):
columns `col` to `end_col` on the 1-based `line`, counted from 0 in UTF-16 code units. It gives `None` for line 0,
a line past the end, `col` greater than `end_col`, or a column inside a character or past the line's end. A
trailing carriage return is not part of the line.

### Symbol cut

`symbol_text(text, range)` gives the text of a symbol's lines: lines `range.start_line` to `range.end_line` of
`text`, counted from 1, each with its own line ending (`\n` or `\r\n`). A last line with no final newline comes
back without one. The range is the one `symbol_lines` gives (see "Symbol lines"). A `start_line` of 0 reads as
line 1. An `end_line` past the last line gives the lines that exist.

`same_lines(original, first, last, shifted, start, end)` (public) is true when raw lines `start` through `end`
of `shifted` equal lines `first` through `last` of `original`, byte for byte, a carriage return kept. A zero,
reversed or past-the-text range on either side gives false. A last line without a newline equals the same line
with one. cli's `--cascade apply` uses it for the stale check on each member.

`line_count(bytes)` (public) gives the number of raw lines `same_lines` reads in `bytes`: each line ends at a
newline, a last line without one counts, and empty input gives 0. A final newline does not add an empty line; a
carriage return is ordinary line content. cli's `--cascade apply` uses it on each member.

`cut_symbol(content, start_line, end_line, start_col, end_col, name, language)` passes the columns to
`symbol_lines` and reads `content` as UTF-8, with invalid bytes replaced,
widens Ting's range over the attribute, doc or decorator run as "Symbol lines" does, and removes the lines from the
widened start to `end_line`. It refuses when `name` is not a whole identifier in those lines. It returns a
`SymbolCut`:
- `symbol`: the widened range;
- `text`: `symbol_text` of the widened range;
- `removed`: the `RemovedSymbol`, including the file without those lines, every other byte unchanged, and the raw
  byte offset where they were removed.

A refusal is `CutSymbolRefusal::Lines(SymbolLinesRefusal)` or `CutSymbolRefusal::Remove(RemoveRefusal)`, and
changes nothing. Its `placed(path)` delegates a `Lines` refusal to `SymbolLinesRefusal::placed(path)`; a `Remove`
refusal gives `path: error`, using the removal error's display.

### Inline

The caller (cli) passes Ting's C3 answer, the definition's source, each calling file's bytes and the language
(see "A file's language" in "Zone promises: cli"). The definition's source is `symbol_text` of the range
`symbol_lines` gives (see "Symbol lines"): A1's lines with the attribute, decorator and `///` lines directly
above them. Any `symbol_lines` refusal, `OtherCode` (`other code shares the symbol's line`, naming the line) included, refuses the inline. The caller maps each call
site's line and columns to the byte span of the called name, as for rename; refactor checks that the span holds the
function's name. Every byte outside a replaced call stays as it was. A refusal changes nothing and names the place
and why. It is exit 1 unless said otherwise. A refusal carries an `InlineRefusalKind`: `UnsupportedLanguage` for
the language gate below, `Refused` for everything else.

`InlineRequest::default()` has empty `name`, `language`, `definition_path` and `definition_source` strings, a
`Refused` verdict with `ting::RefusalReason::Other` containing an empty string, an empty `files` list and no
`delete` lines.

- **The language.** The refactor planner accepts supplied answers for Rust, Python, Go, Swift, TypeScript and TSX;
  TSX uses the TypeScript inline rules. Any other language is refused `not supported for <language> yet`. This
  supplied-answer support does not by itself establish live Ting support. The cli answers an unsupported language
  and Ting's C3 `Unsupported` for a language with exit 3 (exit table, A23). A symbol that is not a function (C3
  `Unsupported` with an id) is refused.
- **Ting's verdict.** `Refused` is refused with Ting's reason as Ting gives it (`Drop` order or `finally` under
  defer, spawn, captures, multi-return), except for `side-effect-arg` when a call is flagged with `side_effects`.
  In that case the refusal names the flagged call's file and line: the first file in request order with a flagged
  call, and the call with the lowest start byte in that file, whether verified or not. The reason is `the call at
  FILE line N has side effects in its arguments`. If no call is flagged, Ting's reason stands and the refusal names
  the definition's file, with no line. A call site with `side_effects` is also refused when processing an inlinable
  verdict, naming its file and line. A parameter with no single name (a Rust pattern) is refused. For Rust and
  Python, a method called on a receiver (`x.f(a)`, `self.f(a)`) is refused. For Go, Swift and TypeScript, receiver
  binding must match the definition and the supplied parameters; a mismatch is refused.
- **A decorated definition.** A definition's source holding a Python decorator (`@`) or a Rust outer attribute (`#[`)
  before its `def` or `fn`, on a line of its own or on the same line, is refused in this build: the inlined body would lose what the decorator or attribute does,
  and an attribute macro rewrites the body as a decorator does. The refusal reason is `a decorated definition`.
  `///` lines are not refused.
- **The body** is one expression or one statement (CHARTER, "What it does" 5):
  - an expression: a Rust tail expression, or `return <expr>`, with or without `;`, in either language, which counts
    as `<expr>`;
  - a statement: one expression statement, `<expr>;` in Rust or an expression line in Python, whose value is
    discarded.

  Which of the two a body is comes from the definition's source, as written: `return`, or a Rust tail with no
  `;`, makes it an expression. C3's body gives the text that is substituted, since Ting may take `return` off it.
  When the definition's source cannot be read as one of the two, including when it is empty, the body is refused.
  A Python backslash followed by LF or CRLF continues the same statement.

  Anything else is refused as not one statement or expression: a `let`, an assignment, a loop (`while let`
  included), a `let ... else`, several statements, and Python's `match` statement.
- **Binding forms in the body.** An expression may hold forms that bind names: in Rust a closure, a `match` and an
  `if let`; in Python a lambda, a comprehension (list, set, dict or generator) and a walrus (`:=`). Each binds names
  over a scope inside the body:
  - a closure's or lambda's parameters: its body (a lambda's defaults are outside it);
  - a `match` arm's pattern: that arm's guard and expression;
  - an `if let` pattern: its first block, not its `else`;
  - a comprehension's `for` targets: the element (key and value for a dict), its `if` conditions and every later
    `for` clause's iterable; the first `for`'s iterable is outside it;
  - a walrus target: Python binds it in the scope where the call stands, so it is judged as below.

  In a Rust pattern, an identifier binds when it starts with a lowercase letter or `_`, with or without `ref` and
  `mut`. The name before `@` always binds, whatever its case (`X @ _` binds `X`). A path (`A::B`), a literal, a struct or tuple-struct name before `{` or
  `(`, and `None`, `Some`, `Ok` and `Err` do not bind. Any other bare identifier (such as `Red` or `MAX`) may be a
  constant or a unit variant: the body is refused with ``the body of `NAME` cannot be read safely: a pattern name
  refactor cannot read``.

  Scopes nest as the language's lexical scopes do: inside any enclosing form that binds a name, the name is that
  form's own. A walrus inside a lambda binds in the lambda's body and is judged there; a walrus inside a
  comprehension binds where the comprehension stands, as Python does; only a walrus outside every lambda is judged
  where the call stands. A closure with no parameters binds nothing. A nested `fn` in a body block binds as under
  "Shadowing and capture". A Rust let-chain is refused as `a let chain`, and an `if let` in a
  `match` guard as `an if let in a match guard`. A bitwise `|` is an operator, not a binding form. Where an arm or a
  closure body ends follows the language's grammar.
- **The call's arguments** run from the `(` after the name to its matching `)`, across lines if need be. They split at
  top-level commas, outside brackets and outside string and character literals. A comment, a macro or an unbalanced
  form among them is refused, and so is an argument holding another call of the same function.
- **Matching arguments to parameters.** The counts must match. Python keyword arguments map to parameters by name. An
  unknown keyword, `*args`, `**kwargs` and an omitted parameter that has a default are refused.
- **Substitution.** Each parameter in the body is replaced by its argument's text, except where a binding form in
  the body binds the same name: inside that scope the name is the form's own and is kept as written. An argument that is not atomic is
  put in parentheses. Atomic means an identifier, a literal, a call, a field or index chain, or a group that opens with `(` or `[` and closes at the argument's end (`(a + b)`, `[1, 2]`). A number literal is
  not atomic where the body puts a `.` straight after the parameter, so `1` there is written `(1)`.
- **Where the call stands.**
  - A call whose value is used takes an expression body, in parentheses unless it is atomic. A statement body there is
    refused, since it has no value.
  - A call used as a statement takes either kind. The call's text is replaced by the body's expression, with its
    `return` and `;` taken off, so the call's own `;` ends it.
- **Names the body uses.** At a call site in a file other than the definition's, the body may name only its
  parameters, literals, keywords and the language's built-in names (Rust's prelude, Python's builtins). Anything else
  is refused in this build, naming the first such name, since the calling file may not import it. A name after `.`
  does not count, and nor does a path from `crate::`, `std::`, `core::` or `alloc::`. Module names such as Python's
  `__name__` and `__file__` are not built-in names.
- **What changes with the place.** In every file, the definition's included, a body is refused when it names
  something whose meaning depends on where it is written or who calls it:
  - in Rust, the macros `line!`, `column!`, `file!`, `module_path!`, `include!`, `include_str!`, `include_bytes!`,
    `panic!`, `assert!`, `assert_eq!`, `assert_ne!`, `debug_assert!`, `debug_assert_eq!`, `debug_assert_ne!`,
    `todo!`, `unimplemented!`, `unreachable!` and `dbg!`, and `Location::caller`;
  - in Python, `dir`, `eval`, `exec`, `globals`, `locals`, `super` and `vars` as built-in names (not after `.`, and
    not where a parameter or keyword argument has that name);
  - in Rust and Python, `await` (including Rust's `x.await`);
  - in Swift, TypeScript and TSX, a bare `await` operator introduced by the replacement. C3 call sites supply no
    async context and Xiu does not infer one. In this build always refuse the entire inline in this case (exit 1),
    name `await` and change no file, even with `--delete`.
    A member or method named `await` (`x.await`), a longer identifier (`awaited`) and the word in a comment,
    literal text or regex text are not operators. Code inside a Swift string interpolation or TypeScript or TSX
    template interpolation is checked for operators, including after a regex within the interpolation. A separate
    block following an `await` expression does not by itself make it a method declaration. An `await` already outside
    the call being replaced, as in `await f(x)`, is not introduced by the replacement. This check never overrides
    Ting's C3 `defer` refusal for an `async` function.
- **Shadowing and capture.** In every file, the definition's included:
  - a name the body reads, other than its parameters, that the calling code binds where the call stands (a local, a
    parameter of the calling function, a closure, lambda or loop variable) is refused, since the body would read the
    caller's;
  - an argument naming something the body binds itself (a binding form above, or a nested function body) is refused
    when the argument is substituted inside that form's scope, since the form would capture it;
    a name after `.` in the argument (a field or method) is not a name it carries;
  - a walrus target binds where the call stands: the body is refused when the target is a parameter, or when the
    calling file names the target anywhere outside the call, since the caller's name would change. The refusal says
    ``the body of `NAME` binds `TARGET` with `:=`, which is a parameter`` or ``the body of `NAME` binds `TARGET` with
    `:=`, which the calling code names outside the call at FILE line N``. The outside-call check conservatively scans
    whole-word matches throughout the calling file, including strings and comments.

  A name a binding form binds is not a name the body reads from outside within its scope: it counts neither for
  shadowing nor for "Names the body uses".

  The shadowing check scans the whole calling file conservatively, not just the call's scope. In a file other than
  the definition's, module-level bindings count too; in the definition's file, module-level items do not count as
  shadowing. A caller binding of a prelude or builtin name counts, as do Rust generic and const generic parameters
  and `extern crate` names or aliases. A Rust function-pointer type does not bind its parameter names. A glob import
  counts as binding every name, except Rust `use self::*` and `use super::*` directly inside a module in the file.
  Where refactor cannot tell, it refuses.
- **Unverified call sites** are listed in `unverified` and never changed, as for rename.
- **`delete`.** The caller passes the first and last of the definition's lines. They are removed as
  `remove_symbol_lines` removes lines, once every call is inlined. If an unverified call site is listed, `delete` is
  refused, since the definition would still be called.
- **Line endings.** A body over several lines is written with the calling file's own line endings.

### Import writers

`import_edits` dispatches to the writer for the language. A language without a writer is refused with
`ImportRefusal::UnsupportedLanguage`, displayed `not supported for <language> yet`. `crates` is read by the Rust
writer only. A writer tested with supplied answers does not establish live `move` support (see "Language support").

`ImportRefusal` implements `Display`. `UnsafeForm` shows `line N: <form> cannot be rewritten safely; nothing was changed`. `UnsafeMove` refuses the move itself, with no line: `<form> cannot be rewritten safely; nothing was changed`; today it is a move to or from `__future__`.

Line edits refer to the original content. `InsertAfter` at 0 means before the first line. Text carries no line ending.
Writers return edits in ascending line order, `Replace` or `Delete` before `InsertAfter` on the same line.
The applier works bottom-up.

For Rust and Python, C2 text starts with `pub`, `use`, `from` or `import`. Lines are joined by `\n` without
indentation, trailing comment or attribute. `from` is absent for a plain Python import. Otherwise it is Ting's module path.
C1 gives no crate for Python or a file outside a library's module tree.

### Rust imports

For `rust`, `import_edits` returns the line edits that make a Rust file import `item` from `new_module` and stop importing it from `old_module`. `crates` gives C1's crate of the old module's file, of the new module's file and of the importing file. The old and new modules are compared and written as the file spells them: in a file of another crate, C1's `crate::rest` is `<lib>::rest`, `<lib>` being C1's crate of the module, as given. A file with no crate counts as another crate. A module with no crate is used as C1 gives it. `imports` is Ting's C2 answer, never a stale one: a stale answer (Ting's `stale: true`) is never given to a writer, and the caller answers it as stale (exit 4); `file_lines` is every line of the file in order (a trailing `\r` is ignored). C2 supplies `line`, `names` and `from`; each import's own lines are read from `file_lines` at `line`, so indentation and trailing comments come from the file.

- Refused before anything is read: an import whose lines are outside the file or do not start with Ting's text (`an import that does not match the file`), and a use with an attribute on its own line (`an attributed use`). This applies to every import in `imports`.
- Forms read: `use a::b::x;`, the same with an `as` alias (kept), and a one-line `use a::b::{x, y};`, each with an optional trailing comment (kept when the use is rewritten in place).
- An import touches the item when its C2 `names` or its code (the text before a `//` line comment, as a whole word) name the item or a name an old entry binds it to, or it is a glob from `old_module` at any brace depth (the module part of an import is compared with the spelled module, so `my_lib::old::*` in another crate is a glob of `crate::old`). A byte of 0x80 or more counts as part of a word. Rust block comments nest; `//` inside a block comment does not start a line comment. Every touching import must be a form above. Top-level is judged by the file line's indentation: an indented import that touches the item is refused (`a use inside a block`).
- A sole old use is replaced where it stands by `use <new_module>::<entry>;` (`<new_module>` as the file spells it, above). When the name is already bound by a use of `new_module`, it is deleted instead. An entry in a group leaves the group (without braces when one name is left), and `use <new_module>::<entry>;` is inserted unless the name is already bound.
- "Already imported" counts only a use of `new_module` that binds the same name, alias included. With no use from `old_module`, `use <new_module>::<item>;` is added unless that holds.
- A new line goes after the last unindented import. With none, after the leading inner block: the last line of the last `//!` line, `/*! */` block or `#![...]` attribute, reached over blank lines, `//` and `/* */` comments (nested ones too), and over what follows a closing `*/` on its line; with none of those, before line 1. An inner attribute can span lines with both brackets and nested block comments open; both depths carry across lines. The rest of its closing line is read for further inner constructs. An indented import is never the insertion point.
- Attributes: a deleted use takes the outer attribute lines directly above it with it (an attribute line as in
  "Symbol lines"); a use replaced in place keeps them.
- Refused, naming the line and form, with nothing edited:
  - a glob, `self` in a group, nested braces, a leading `::`, a relative path, a use over several lines, a use inside a block, a re-export, two statements on one line, any other form not read;
  - where the writer reads the lines above a use (a deleted use, a group whose name moves, a use of the new module): an attribute over several lines, an attribute separated from its use by a gap, a stray closing bracket after whole attributes, and a multi-line block comment above the use;
  - an attributed group whose name moves (`an attributed use group`), and an attributed use of the new module (`an attributed use of the new module`);
  - a touching import, from any module, that binds the name the item is bound by to a different item (`a different item of the same name`).

### Python imports

For `python`, `import_edits` reads C2 and file lines the same way for `from <module> import <item>`. The Rust and
Python writers are reached only through `import_edits`; they are not refactor's public surface.

- Forms read: `from m import a, b`, aliases, and parenthesized imports over one or several lines. A one-line import keeps its trailing comment when rewritten in place. A `from` keyword followed directly by a dot starts a `from` import; `from.x import a`, `from.import a` and `from .import a` are relative imports and are refused when touched.
- Plain `import m` lines are never edited, but count as imports when a line is placed and when a name clash is judged. An import line with at least one nonempty statement and no `from` statement is treated as plain. For clash checking, a plain import line may contain several statements separated by semicolons; each `import` statement among them is read. Semicolons inside strings or comments do not split statements.
- For classifying an import and finding an old-module glob, a physical line ending in a backslash outside a comment is joined to the next line before statements are read; a backslash inside a comment does not continue it. A `from` keyword continued this way is recognized as a `from` statement. For plain-import clash checking, the same comment-aware logical lines are read: a backslash inside a comment does not hide the next line. A backslash continuation is treated as whitespace at a statement's start, after `import` and between entry parts.
- An import line containing a `from` statement beside another statement is refused as `an import form the writer does not read` when the move touches it: the item's name or an old binding appears in Ting's names or as a whole word in its code, or it contains a glob from `old_module`. The refusal names the line; an untouched line is not refused on that account. A backslash-continued glob from `old_module` is also treated as touching: alone it is refused as `a backslash continuation`, and beside another statement as the unread form.
- Each import from `old_module` keeps its own binding (its alias, else the item's name). A sole name is replaced where it stands by `from <new_module> import <item>` with its alias, or deleted when that name is already bound. When the item shares the import with other names, it loses the item, and the new line is added after the last unindented import.
- "Already imported" counts only an unindented `from <new_module>` import of the item that binds the same name, alias included, or an earlier import from `old_module`. With no import from `old_module`, the line is added unless that holds.
- A new line goes after the last unindented import (plain ones included). With none, after the shebang, the coding line, leading `#` comments and the module docstring. An indented import is never the insertion point, and an indented import that touches the item is refused (`an import inside a block`).
- Refused, with nothing edited:
  - the refusals before anything is read, as above (`an attributed use` is judged by the same `#[` start-of-line test);
  - a glob from `old_module`, a relative import, a `__future__` import, an import inside a block, a backslash continuation, an import form the writer does not read, a moved name that shares its line inside a multi-line parenthesized import;
  - any import binding the name the item is bound by with something else, plain `import x` and `import x as y` included (`a different item of the same name`);
  - a move to or from `__future__`, as `ImportRefusal::UnsafeMove`.

### Go imports

Matching package paths need no import edits. For a move between packages, changing an import path does not
rename a qualifier. The planner's safeguards for qualified uses still apply.

- Before replacing or deleting an unaliased import, require both the old and new C1 `package_name` values to be
  known, nonempty and equal. Otherwise refuse. Two empty C2 `names` lists do not establish equality. Never infer
  a package name from a path, even if the last segments match.
- Keep an explicit alias and the surrounding spelling when replacing a matching path. Delete an obsolete line
  only if an equivalent destination import already supplies the same binding and the line shares no other code.
  When several imports bind the old package, check verified moved-item uses against their bindings together. Refuse
  if an edit would break a remaining use of an old binding.
- Insert an import only for a verified B1 `use` of the moved item that remains in that file outside the destination
  package and needs the new binding. An import entry, a name-only match or a use moving with the definition is
  not evidence. If the only source-file uses are verified recursive calls inside the cut and the source has no old
  import, the planner skips a speculative source import. Refuse an insertion without remaining-use evidence. Do not
  insert a duplicate or a self-import. If needed, insert after the package clause; refuse if the clause is missing.

These checks also apply when the writer is given only supplied answers. Missing evidence is not permission to
edit. A verified bare use is not by itself served by an ordinary qualified import; unsafe dot-import changes are
refused. The public `import_edits` dispatch has no package-name or use evidence and is conservative rather than
inventing it. A refusal names the importing file and reason, exits 1 and leaves the whole move unwritten.

### Swift imports

For a move of `X` from module `A` to module `B`, use the C1 module names and C2 import forms in
`SPEC-ting-xiu.md`. A move within one module needs no change to imports of `X`. The public `import_edits` dispatch
has no verified-use evidence and does not insert an import based on an assumed use; move planning uses its supplied
reference evidence.

- Never remove or retarget a whole-module `import A` as part of this move, even if `X` is the only known use.
  Keep the entire line, including any attributes, access modifier and comment. This also applies to `@testable import A`.
- A scoped import of the moved item, such as `import struct A.X`, follows `X` to `B`. Change only the module name,
  keeping the kind, attributes and surrounding text. If the file is in `B` or already has the equivalent scoped
  import, remove the obsolete scoped import instead. Leave scoped imports of other items alone.
- In a file outside `B` with a verified use of `X`, add one `import B` if neither an existing import nor a retargeted
  scoped import makes `X` available. `import B` and `import struct B.X` for the moved struct suffice; `import struct B.Y`
  does not. Insert after the last import, or before line 1 if there are none. Do not copy attributes from `import A`
  onto the new line. A file in `B` needs no import of its own module.

### Creating a move's target file

`plan_target_file` answers what a move needs to create a
target file that does not exist, as data. It writes nothing; the caller applies it all in one batch.
- **Facts:** `TargetFacts` gives the new file's module path, its parent (the file declaring its parent module) and its
  crate. It also gives the `use` or import lines the new file needs, every line of the parent file, and where the
  rewritten references are, as `ReferenceSite`s (file and crate). For Python it adds whether the target folder has
  `__init__.py` and whether its sibling folders do.
- **Rust:** `lines` are the new file's `use` lines and nothing else (no `//!`
  doc). `parent_edit` is one `ImportEdit::InsertAfter` adding `mod <name>;` to the parent:
  - after the parent's last top-level `mod <name>;` declaration, so that declaration's attribute lines stay with it;
    inline `mod x { }` blocks don't count. Braces inside Rust literals, including raw strings and character literals,
    do not change the nesting depth. Nested block comments are read through their matching close, and code after the
    close on the same line is considered;
  - with no such declaration, after the leading inner block, as above;
  - with the least visibility the references need: private when all are in the parent file, `pub(crate)` when any is
    elsewhere in the crate, `pub` when another crate refers.
- **Python:** `lines` are the import lines. `init_file` is true only when the
  target folder lacks `__init__.py` and its siblings have one; the file is created empty.
- **Refusals:** `TargetRefusal`, one plain sentence, nothing changed: `ModClash` ("line N: the parent
  module already declares mod <name>; nothing was changed"); `CrateRoot`, when the parent is null ("the target is a
  crate root, which has no parent module to declare it in; nothing was changed"); `UnsupportedLanguage`
  ("not supported for <language> yet").

## Zone promises: ting

### Availability and errors

For the commands in each part see `SPEC-ting-xiu.md`, parts A–C. `answers` is true only when `ccting` is found, `ccting --help` exits 0 and its Commands table lists every command of the part (`ccting <cmd> --help` exits 1, so it cannot be probed per command).
When a required part is missing (see [Commands](#commands), lines 13–20), cli exits 3 with
“Code Chi Ting is not available”.

`answers` runs `ccting` with input and errors discarded. The typed calls run `ccting <command> --path <repo> --json <operands>` with no working directory set, and `parse_check` writes the content to stdin. None writes a file. Dependencies: `serde` and `serde_json`, no other workspace crate.

A relative repository is relative to the caller's working directory. `TingError` implements `Display` and
`std::error::Error`.

- `NotAvailable`: no `ccting` on PATH, or it cannot start, or `repo` is not an existing folder.
- `Failed`: reports stderr when `ccting` exited non-zero (a usage error, or no index at or above the folder). `code` is `None` only when a signal killed it.
- `Unreadable`: stdout was not the expected JSON, or the output could not be collected.
- `OutsideRepo`: `ccting` answered from the index at `index`, not from `repo`'s own.

- The cli maps `Failed`, `NotAvailable` and `Unreadable` to exit 3 and `OutsideRepo` to exit 1 (refused).
- `ccting` answers from the nearest index at or above `--path`, so every typed call except `parse_check` (its answer has no `indexState`) refuses an answer whose top-level `indexState` names no folder equal to the canonical `repo`. On Windows both are compared in plain form: the `\\?\` verbatim prefix (`\\?\UNC\` included) is dropped and the drive letter's case is ignored.

### Answers

`not_found` and `NotCaughtUp` are answers, not errors. Lines are 1-based and inclusive. `end_byte` is exclusive.
A1 gives a symbol's place and source or reports ambiguity, a stale file, a file not indexed, or no match. An A1
`not_indexed` value of `true` or a string gives `SymbolAnswer::NotIndexed { id, file, hash }`; the string is not
retained. All three fields are required, otherwise the answer is `Unreadable`. A stale answer takes precedence;
`not_indexed: false` or an absent value falls through to the other answer shapes. A2 lists the file's symbols
or reports stale or no match. A stale answer gives only the disk hash, no lines, bytes or source.
A3 writes nothing and changes no index. It reports success, syntax errors or why parsing is unsupported.
Syntax errors give a message, 1-based line and 0-based column in UTF-16 units. A4 separates accepted paths
from refused paths with their reasons.

B lookups keep every ambiguous candidate as in [Answer](#answer), line 40. `NotCaughtUp` gives guidance
and completeness instead of an answer when the index has not caught up. The caller refuses with exit 3.
With several ids, `orphaned_by` takes the first that matches none or several as the whole answer (`NotFound` or `Ambiguous`). A `NotFound` message quotes the id that failed; an `Ambiguous` answer does not name it, so ask each id on its own to find which.

B1's `col` and `end_col`, and a C3 call site's, count UTF-16 units from 0, as A3's columns do; lines count from 1.

For file hashes see line 7. A deleted file has no hash. `stale` means the index for that file is behind disk.
`references` leaves out the places of a stale file; `reachable` and `orphaned_by` keep the entries of a stale file. A file-level use has no caller id.
Completeness and reasons are passed through. The caller decides what to do with an incomplete answer.
An answer that says Ting's index is behind one file (A1, C1's `files[].stale`, C2, C3) is stale: exit 4, as A1's is
(line 540). `NotCaughtUp`, which gives no answer at all, is exit 3.
Known reasons are `NotIndexed`, `Unresolved`, `NameOnly`, `Dynamic` and `Stale`. `Other` keeps Ting's text.

C1 accepts `rust` and `python`. Other languages give `Unsupported`. `NotFound` means no module path;
there is no hash for a file not on disk. In a found answer only file and language are required.
`FileModulePath::default()` has empty `file` and `language` strings and `None` for every optional field. A supplied
found C1 answer retains `package_name` as an optional string independently of `module_path`; an absent or null
`package_name` is `None`. This typed answer alone does not establish live Go support.
C1 and C2 leave `files` absent until Ting sends it. For Go, Swift, TypeScript and TSX, implement and test Xiu's
part against the [M3 answers](SPEC-ting-xiu.md#m3-package-boundaries-imports-and-inline-for-go-swift-and-typescript).
The language limits here describe live commands, not a hold on independent work.

C2 reports stale separately, never as a field of found imports. Past the time bound it returns only file
and disk hash (caller answers stale, exit 4). `NotFound` means outside the repo or no readable regular file.
The hash is absent when Ting sends none. The caller refuses the whole call with Ting's message (exit 1).
C2 can also report an unsupported input.

C3 treats ids as opaque. A checked answer uses B's lookup rules. Stale gives only the disk hash (exit 4).
`Unsupported` has no id for other languages and an id for a symbol other than a function or method.
An inlinable verdict gives the body and parameters. Rust patterns have no parameter name. A named first parameter
with explicit `text: null` is decoded with an empty `InlineParam.text`; written text is preserved. Missing `text`,
or null text on any other parameter, makes the answer unreadable. Refusal reasons are `Defer`, `Spawn`, `Captures`,
`MultiReturn`, `SideEffectArg`, `NotSingleStatement` or `Other` for unknown kinds; `Other` preserves the supplied text,
including `inout`, `receiver`, `generic` and `private-name`.
Call-site columns span the called name. The kind is absent until Ting sends it. Completeness is optional.

### Test support

`teardown_state_dir` and `TeardownReport` are test surface: they exist only with the crate's `test-support` feature,
which only tests turn on (a dev-dependency), so `ccxiu` carries neither. They are the one teardown of a private Ting
state folder (`CCTING_STATE_DIR`) that a test made; every test that runs `ccting` under one calls it rather than
keeping its own.

`teardown_state_dir(folder)` runs `ccting daemon --stop` with `CCTING_STATE_DIR` set to `folder` on that command
only, and only when `folder` holds `server.pid` or `builder.pid`. If neither remains afterwards it attempts to remove
`folder`, even if the stop failed; if one remains it keeps `folder`. It does not change the caller's environment,
never kills a process by a pid read from a file, and never panics. It returns a `TeardownReport`:
- `stop`: absent when no marker was there; else the stop command's output, or why it could not run;
- `remaining`: the markers still there after the stop;
- `removed`: the removal's result, `Ok` when `folder` was kept.

On Windows, removal failures with OS error 32 (sharing violation) or 5 (access denied) are retried after 100 ms,
up to 5 seconds of total waiting. If the last attempt fails, `removed` reports that error; other errors return without
retry. On other platforms removal is attempted once.

The caller decides what a report fails: a marker left behind is a server still running, and the test fails naming
the folder it kept.

## Zone promises: cli

The binary constructs `ting::LiveTing` and passes it to `run_main(words, host, ting, cwd, stdin, stdout, stderr)`;
`host.disk` is `files::RealDisk`, and `host.moot` supplies the program's `MootRunner`. The command logic accepts
`&dyn ting::Ting`, `&dyn files::Disk` and `&dyn MootRunner`, so tests can supply `ting::FakeTing`,
`files::MemoryDisk` and a runner stand-in. `MootRunner::locate(&self, env)` returns an optional program path;
`run(&self, program, args, deadline)` returns whether the run succeeded. `commit_planned` takes the supplied disk and
passes it to `edits::apply_within_on`. Target and new-folder checks, current-file reads, symbol and ordinary batch
writes, undo and recovery (including their dry-run plans and the undo overlap check), savings-log append and its rotation
size check, and MOOT day-marker reads and writes use the supplied disk. Append errors are ignored. For `write` and
`edit-file`, a refused current-file
read maps to a refused answer with kind `path_refused`; a disk read error remains a failed answer (exit 5).

### Edits refusal kinds

For an edits `Answer`, the CLI derives its internal kind from the typed `RefusalCause` on refused, stale and unavailable outcomes, not from the reason text. Batch `edit_file` planning refusals use the same mapping and prefix the reason with `item <n>: `. Each cause maps to its corresponding CLI kind; `FileExists` maps to `path_exists`, `FileMissing` to `path_missing`, and `NotIndexed` to `not_indexed`, never
`ting_unavailable`, whose next step is to install ccting. A refused answer with candidates uses `symbol_ambiguous` regardless of cause. A written answer has no kind. Ting's outside-repository error maps to `other_folder_index` both through edits and in CLI Ting lookups. A files `Refused` maps to `path_refused` whatever its `why`; cli and edits choose by `why`, never by the reason text. No text, JSON answer or exit code changes with `why`.

CLI symbol-place resolution uses `edits::resolve_symbol` and maps its typed refusal through the same answer path.
A stale A1 answer has internal kind `index_behind`; a Ting-unavailable error has kind `ting_unavailable`.

The 24 kind names are listed under [MOOT-aware mode](#moot-aware-mode) above. The kind is not printed in the text or JSON answer. MOOT event memories include it only for refused outcomes, as described there.

### The command line

`ccxiu --help` prints the commands and flags. See also `CLI-SPEC-codechi.md`. The shared flags on line 3
come before the command. `-h`, `-q` and `--repo=<path>` are accepted. An unknown flag there exits 2.
`--describe` prints one line, `ccxiu: change source code by name: ...`. `--version` prints `ccxiu 1.1.0`.

For [Commands](#commands), lines 13–22, the first argument is positional except for `batch` and `stats`,
which take no positional arguments. The second argument of `rename` and `move` is positional too.
`stats` ignores `--repo` and needs no repository. `batch` takes a nonempty JSON array of objects via `--items`.
Its `edit` takes symbol and old and new source. `edit_file` takes path and old and new strings, optionally
`replace_all` and `base_hash`. Only `move_file` takes a destination.

A main argument given as a flag exits 2. Every other argument is `--<name>` with `_` written as `-`, then its value
(`--old-string x`, or `--old-string=x`). A flag argument (`--dry-run`, `--replace-all`) is bare, or followed by `true`
or `false`. A word that fits no argument, an argument given twice and a missing
required argument exit 2.

Flags beat environment variables. `CODECHI_REPO` defaults to the current folder. The repository must be a folder
or the command exits 2. `CODECHI_FORMAT` accepts `text` or `json` (otherwise exit 2). `CODECHI_NO_COLOR=1`
disables color. Cli passes `CODETEAM_ZONE_WALLS` to files for batch, undo, recovery, edit-file and write.

### The answer

For the common keys, candidates and final lines see [Answer](#answer), lines 33–43. `ok` is true for `written`
and `planned`. In exit-code order (lines 77–82), outcomes are `written` or `planned`, `refused`, no answer
for usage errors, `unavailable`, `stale` and `failed`.

An unreadable command line prints nothing on stdout. Stderr gets `ccxiu: <why>` and `next: ccxiu --help`.

`files` is always present. Cli omits absent hashes and endings. For changed lines see [Zone promises: edits](#zone-promises-edits).
Written and planned batches and undo carry `batch_id`. Only nonempty `candidates`, `recovered` and `kept`
appear. A success reason can explain a skipped check or failure to notify Ting. A recovery notification note
can appear on any outcome.

Text starts with `<verb>: <outcome>`, then `file <path> <hash>` per file (omit a missing new hash),
`batch_id: <id>`, `reason: <why>` and candidates, one item per line. Recovery lines come next:
`recovered: batch <id> undone`, then `kept: batch <id> outside the walls: <path> <path>` per kept record.
JSON reports the batch id and action for each recovery. Both formats use `would be undone` on dry runs.
For kept records JSON gives the batch id and repo-relative paths with `/`. See line 122 for the end of `next`.

### Edit-file and write

For path checks and dry runs see lines 103–119. Before reading, cli uses `check_target` on the resolved target,
following a final link for replacement. `write` with `absent` uses create instead. A wall refusal leaves `files`
empty and gives `<target>: outside the zone walls: <path>`. A dangling folder link inside the root gives
`<target>: is under a dangling symlink: <link>`, with the link as written. In these answers, `<target>` is the
repository-relative target path, as it is for an existing path, a path under a file, or a disk error.

`edit-file` requires an existing UTF-8 file. A missing parent counts as a missing file (line 110).
The hash guard runs before matching. See [Zone promises: edits](#zone-promises-edits) for `absent` and line 97
for matching. A replacement write takes the existing file's ending when it contains a line break.

For A3 and A4 see lines 98–99. The parse check runs even on dry runs when Ting answers A. A parse refusal
names the first error's line and column. An A3 answer of `parses: false` with an empty `errors` list is still a
parse refusal, with the same exit code; it names no line and reads `<path> would not parse`. If Ting is unreachable, fails or has no parser, the write goes ahead
and `reason` explains the skipped check. Another folder's index is refused. If notification fails, `reason`
joins the parse and notification notes with `; `. The next step is
`run ccting changed <path> once Code Chi Ting answers, or let its watcher catch up`.

`edit` (line 13) asks Ting for the symbol (A1). An ambiguous name is refused with its `candidates` (line 40, exit 1).
The symbol's file is checked against the root, then the walls (line 104), then kept records (lines 120–124),
all before it is read, as for a batch `edit` item. The edit is then planned and written as `edit-file`'s is:
hash, old text, parse check and Ting told. `edit` exits 3 when Ting does not answer A. The first refusal that
applies answers, in this order, for `edit` and a batch `edit` item alike:
1. Ting's answer: not found, ambiguous, or Ting's index stale;
2. the root, then the walls, then kept records;
3. what the read shows: a stale hash, old source not found, or a parse error.

`rename` and `delete` use Ting's part B and the refactor crate; their answers and batch records are described under
[Rename and delete](#rename-and-delete). They exit 3 when Ting does not answer the part they need.

`move` uses Ting's parts B and C and the refactor crate; its answer and batch record are described under
[Move](#move). It exits 3 when Ting does not answer a part it needs.

`inline` asks A1 for the definition, determines its language and asks C3 for the inline verdict and call sites. When
the definition file's bytes match C3's hash but not A1's, the file changed between the two answers: stale, exit 4,
`<file>: stale hash`. It
lists unverified sites without changing them; `--delete` refuses if any are present, before checking paths. Only files
with a verified call site, plus the definition file under `--delete`, are checked against the root, walls and kept
records and then read. The definition file is also read, inside the root, for the definition's lines (see "A
symbol's lines" under "Rename and delete"), whether or not it changes. Their hashes are checked against Ting's
answers. The refactor crate plans the rewrite as
under [Inline](#inline); changed files are written in one batch and Ting is told of them (A4). Unsupported language
or an unavailable Ting answer exits 3, a stale answer or hash exits 4, and an inline refusal exits 1.

### Batch, undo and recovery

Before each repository command, cli uses files' recovery (lines 95 and 120–124). Usage errors recover and
change nothing. A stop answers instead of the command with the stop's code and earlier recoveries.
Undo reads its record's paths without writing before recovery. A pending id or a record outside the walls is refused.

After a recovery that put files back, Ting is told once of the restored paths (not under `--dry-run`). If it is not told, `reason` says why, and the catch-up `run ccting changed <paths> …` is `next` on a written answer (restored paths, then the paths written) or follows the command's own `next` on any other answer. This holds on a recovery's stop answer too: Ting is told of the files put back before the stop.

For write, edit-file and undo the first kept record overlapping any path answers for the whole call.
The plain comparison uses the canonical root even under a dangling link. The resolved comparison uses
`files::resolve_path`. The reason names the call path, batch and kept paths. For batches see the two passes
in [Writing](#writing), lines 92–94.

- First-pass refusals prefix `item <n>: `, even before reading a repeat record. A move checks source first,
  then the destination normalized by text. `check_new_folders` gives `<destination>: outside the zone walls: <folder>`
  for a folder above the walls. A read failure gives `item <n>: could not resolve <destination>: <os error>` (5).
- An outward path gives `` `<path>` leads out of the repository. `` This includes `..` above the root.
  Otherwise a `..` gives ``<path> has a `..` part; give the path from the repository root without one.``
  A dangling folder link whose text stays inside gives `<path>: is under a dangling symlink: <link>`.
  These checks apply with or without a hash.
- `edit` items name no path, so the first pass has none of theirs to check; when Ting does not answer A, the
  batch is unavailable (3). In the second pass each `edit` item is planned in its place, as `edit` is: its file,
  known from Ting's answer, is checked against the root, then the walls, before it is read, and against kept
  records. Its refusals take the `item <n>: ` prefix, and an ambiguous name lists its `candidates` (1).
- Planning follows the repeat check. Files' planning refusals name the path without the item prefix; an
  `edit_file` item's edits planning refusal takes it (see "Edits refusal kinds"). A source or `edit_file`
  target under a file or at a folder is refused before reading it. No record is made. A move never replaces
  anything. Even a dangling or outward destination link gives `<dest> already exists` in pass two.
  For link sources see lines 107–110. Their default old hash is `link_hash` and `old_chars` is zero.
- A finished repeat lists the record's files without changes or session credit.

### Language support

What each operation does today in the five languages parity covers (M3). Each cell is one of:
- **tested:** it works, and the named `make accept` rows prove it with real Ting;
- **waits on Ting:** the live operation still needs the named answer from Ting. Xiu can implement and test its
  part with supplied answers in the meantime;
- **gap:** Xiu's own work still owed.

TypeScript includes TSX unless a cell says otherwise. Evidence is `make accept` at develop 6834d806, macOS. No
Windows acceptance case has run yet.

| Operation | Rust | Python | Swift | TypeScript | Go |
|---|---|---|---|---|---|
| edit (symbol) | tested: a10-a13 | tested: gap_python_edit_* | tested: parity_edit_swift | tested: parity_edit_typescript, parity_tsx_edit | tested: parity_edit_go |
| edit-file, write | tested: a1, a2, a4 | tested: parity_file_verbs_{edit_file,write}_py_{written,refused} | tested: parity_file_verbs_{edit_file,write}_swift_{written,refused}; a broken file names no line (Ting gives none) | tested: parity_file_verbs_{edit_file,write}_ts_{written,refused} | tested: parity_file_verbs_{edit_file,write}_go_{written,refused} |
| rename, same file | tested: a14 rust | tested: a14 python | tested: parity_rename_swift | tested: parity_rename_typescript (and `$` rows), parity_tsx_rename | tested: parity_rename_go |
| rename, across files | tested: a14 rust | tested: a14 python | waits on Ting: verified cross-file uses (task 239) | TypeScript tested (parity_rename_typescript); TSX waits on Ting: JSX element tag uses (B1) | waits on Ting: verified cross-file uses and `go.mod` (task 239) |
| delete | tested: gap_rust_delete_* | tested: a17, parity_crlf_delete_python | tested: parity_delete_swift*, parity_delete_attr_swift_* | tested: parity_delete_typescript*, parity_tsx_delete | tested: parity_delete_go* |
| delete --cascade | tested: gap_rust_delete_cascade | tested: a18 | tested: parity_cascade_swift* | tested: parity_cascade_typescript* | tested: parity_cascade_go* |
| move | tested: a19, a20 rust | tested: a19, a20 python | waits on Ting: C1, C2 (refusal pinned: parity_unsupported_move_swift) | waits on Ting: C1, C2 (refusal pinned) | waits on Ting: C1, C2, boundaries (refusal pinned: a23) |
| inline | tested: a21, a22 rust | tested: a21, a22 python | waits on Ting: C3 (refusal pinned) | waits on Ting: C3 (refusal pinned) | waits on Ting: C3 (refusal pinned: a23) |
| batch | tested: a6, a7 | tested: parity_batch_python | tested: parity_batch_swift | tested: parity_batch_typescript | tested: parity_batch_go |

A refusal test proves that the files stay unchanged, not that the operation works. `.pyi` files are refused by
every symbol verb until Ting indexes them ("A file's language").

### A file's language

No Ting answer names a file's language, but `plan_inline`, `import_edits`, `plan_target_file`, `symbol_lines`,
`rewrite_file`, `rewrite_plan` and C1 each take one.
cli takes it from the file's extension: for rename, each referencing file's own extension; otherwise the extension of the symbol's file, which A1 gives: `.rs` is `rust`, and `.py`, `.pyw` and `.pyi` are
`python` (`.pyw` because Ting's table maps it to Python; `.pyi` is kept, since Xiu already reads it). Ting does not index
`.pyi` today (cli-pyi-fixture, ccting 1.1.8); Xiu has asked Ting to index it as Python. Until then a `.pyi` symbol is
not indexed, as below. **Not indexed.** An A1 answer with `not_indexed` set to `true` or a reason string is not an unreadable answer: its outcome is
`unavailable` (Ting does not answer the question the verb needs), cause `NotIndexed`, kind `not_indexed`; the verb exits 3, the reason reads `<file> is not in Ting's index`, nothing is written, and the next step reads
`change <file> with edit-file, which needs no symbol answer`. A `--cascade` member whose A1 answer is not indexed gives the same
answer as a root would, naming the member's own file as `<file>`, with no further path prefix. For any other extension, `inline` and `move` answer `not supported for <language> yet` (exit 3, A23) before
asking Ting anything more. `delete` works in every language Ting answers for (MISSION): `symbol_lines` reads Rust,
Python, Swift, TypeScript, TSX and Go runs and takes none in any other. `<language>` is the name Ting's full language table gives that extension, in lower case: the table is Ting's
`crates/shared/src/language.rs` and `crates/source-files/src/language/extension_map.rs` (at Ting 7917904d25: 41
languages). So `.ts`, `.mts` and `.cts` are `typescript`, `.tsx` is `tsx`, `.js`, `.mjs`, `.cjs`, `.xsjs` and
`.xsjslib` are `javascript`, `.jsx` is `jsx`, and `.hxx`, `.metal`, `.cu` and `.cuh` are `cpp`. An extension the table
does not have gives the extension itself, in lower case. Extension matching ignores ASCII case, including for Rust and
Python. The extension is read as Ting reads it: a file whose name starts with a dot and has no other dot (`.bashrc`)
has the extension `bashrc`, not none. The extension is read from the file name only, never from a folder in
the path (`dir.v2/Makefile` has none). A name ending in a dot (`a.`) has none. Lower case is Unicode lower case, as
Ting's. A file named exactly `.py` is `python` by the same rule; whether it can be a move target is decided by
move's own target checks. For a file without an extension, the refusal reads `not supported for files
without an extension yet`. The table serves this text only.

For `edit` and a batch symbol edit, the file in the not-indexed next step comes from the target id before `::` (or
the whole target if `::` is absent), not from the reason text.

### Rename and delete

- **An incomplete answer.** A part B answer with `complete: false` is refused (exit 1), the reason naming Ting's
  reasons as Ting typed them. Unverified places are not this: Ting saw them, and they are listed (A16).
- **Name-only places.** Ting marks an answer with unverified places `complete: false` with the reason `NameOnly`.
  When `NameOnly` is the only reason, the answer is not incomplete:
  - `rename` goes ahead, lists those places in `unverified` and leaves them untouched;
  - `delete` is refused (exit 1), listing the places in `unverified` where Ting gives them, since each may still
    reach the symbol;
  - `--cascade apply` stops at a member with such places, as at a member B2 still reports reached.

  Any other reason still refuses.
- **No such symbol.** A part B `NotFound` is refused (exit 1) with Ting's message, and nothing is written.
- **Answer keys.**
  - `unverified` lists `{file, line, column}` for each place left untouched, the line from 1 and the column from 0 in
    UTF-16 units, as Ting gives them.
  - `chain` lists the ids `--cascade preview` or `apply` found, root first.
  - `removed` lists the ids removed, in order.
- **A caller with no id**, a use at file level, blocks a delete like any caller, named `<file>:<line>`.
- **A symbol's lines** are what refactor's `symbol_lines` gives (see "Symbol lines" in "Zone promises: refactor"):
  A1's lines with the attribute, decorator and doc lines directly above them, which A1 leaves out. `delete` removes a
  symbol's lines, and so do `inline --delete` and `move`, so no attribute, decorator or doc line is left to fall onto
  the next item or to end a file. cli reads the file and calls refactor's `cut_symbol` for `delete` and `plan_move`
  for `move`; `inline --delete` passes the range to `plan_inline`. For `delete` and `move`, a `symbol_lines` refusal answers exit 1 as
  `<file>:<line>: <reason>`; an outside-file range instead gives `<file>: <reason>` with the requested range and file
  line count. In `--cascade apply`, the root's run is checked before the first write and each later member's when that member is
  reached. A refusal there is a failure part-way (see "Where a cascade stops"): exit 1, naming the
  line, with the members already removed staying removed. `--dry-run` finds it without writing.
- **Reads.** `rename`, `delete`, `move` and `inline` read through `files::read_within`, checking the root and walls
  on each file read, including later cascade members and an inline definition file. A folder is refused as
  `is a folder` (exit 1); a link leading outside the repository is refused at the read.
- **Before the first write,** every file the call will change is checked against the root, the walls and kept
  records. For a cascade, that is every file of the chain.
- **Batch ids.** A `rename` or `delete` is recorded under the SHA-256 of its canonical `{verb, symbol, args}`. Each
  step of `--cascade apply` is its own change: it is recorded as the `delete` of that member, with its own record and
  its own A4.
- **Each member's own A1.** Before cutting a member, `--cascade apply` resolves it by its own A1 answer: not found
  or ambiguous is refused (exit 1) at the member's file, and stale is exit 4. When the lines the cut takes, at the
  numbers shifted by earlier cuts, do not hold the text of the member's A1 lines, the answer is stale (exit 4) at the
  member's file (`<file>: stale hash`). The check compares text, so a dry run's different line numbers are not stale.
  When the shifted range extends past the file, a mismatch in any line still inside the file gives stale (exit 4);
  if every in-file line matches, the outside-file range is refused (exit 1).
- **Where a cascade stops.** `--cascade apply` asks B2 again before each member after the root. At a member B2 still
  reports reached, it stops (refactor's `Stopped`). That is the cascade's end, not a refusal: it exits 0, the answer
  names the member and its callers, and `removed` lists what went. A failure part-way (stale, disk) answers with its
  own code. Members already removed stay removed and are listed in `removed`.
- **`--cascade apply --dry-run`** runs the same checked steps and writes nothing. Ting has not seen the planned
  removals, so for each member after the root, B2's callers that are earlier members of the chain are taken as
  removed. A member left with no other caller is not reached. Any other caller, a test-only caller without
  `allow_test_callers`, `from_outside` or name-only places stop it as in a real run (exit 0). The answer has the
  real run's `removed`, `files` and `batch_id`s. Each file's `old_hash` is the hash of its planned bytes before that
  member. Where a caller lies inside a removed member but Ting names it by its own id, the dry run stops and a real
  run might not: a dry run may stop earlier, never later.

### TypeScript move policies

For TypeScript and TSX supplied-answer move planning, cli reads three independent top-level booleans from
`~/.config/ccxiu/config.toml` and passes them to `TsOptions`. Each omitted key defaults to `true`, matching the
supplied-answer planner. These keys and the project config reader are in place for planning; live TypeScript and
TSX move support remains gated by the language checks and Ting answers.

| User key | `TsOptions` field | Default | When `false`, refuse a move that needs to… |
|---|---|---|---|
| `ts_allow_aliases` | `allow_aliases` | `true` | rewrite the moved binding with an `as` alias in a named import or re-export (`alias disabled`) |
| `ts_allow_reexports` | `allow_reexports` | `true` | rewrite a named `export … from`, including `export type` (`re-export disabled`) |
| `ts_allow_type_imports` | `allow_type_imports` | `true` | rewrite `import type`, `export type` or a binding marked `type`, or insert `import type` for a remaining use of a moved interface or type alias (`type import disabled`) |

Only the moved binding counts. For example, moving `X` in `import { X, Y as Z } from './a'` does not need aliases.
Rewriting `export type { X as Z } from './a'` needs all three permissions. Check re-export, alias, then type-only;
the first disabled policy refuses the whole move (exit 1, no writes). Name the file, the reason and the key to set
to `true`. cli selects that key from the typed `MoveRefusal.policy`, not from the reason's wording; a refusal with
no policy adds no setting advice. Enabling a form never bypasses ambiguity or safety checks. `as` aliases are not
`tsconfig` path aliases.

Separately, cli supplies `read_config` for the project's actual `tsconfig.json` files during TypeScript and TSX
planning, even when all three policies use their defaults. Never use the default no-config reader for a live move.
Project files do not set the user's policies.

For TypeScript and TSX, apply these checks to each `tsconfig.json` candidate and each relative `extends` file:

- Check the repository root and walls through the files interface. If the final path component is a symlink,
  refuse without following it, even if its target is inside the root or the link is dangling. A `None` from
  `read_within` alone does not prove absence (see the files read contract).
- Only a genuinely absent candidate permits the search to continue. A required `extends` base that cannot be
  found is an error. A present config must be a readable regular file containing a strict JSON object. This build
  does not accept JSONC comments or trailing commas. Comment markers inside JSON strings are ordinary text.
- A link refusal, read error or parse error refuses the whole move (exit 1). Name the config path and reason,
  write nothing and do not fall back to another config or to the no-config case.

### Move

cli reads the files for `move` and passes them to refactor's `plan_move`; it prepares the returned writes for a files batch.
Every file it changes is written in one files batch, recorded under the SHA-256 of `{verb, symbol, args}`, and then
Ting is told of each path (A4).

- **What Ting is asked.**
  - A1 for the symbol's file and lines; an ambiguous name is refused with its `candidates` (line 40, exit 1).
  - B1 for its places. They name the importing files: each file with a place other than the definition, the source
    file included when the symbol is used there.
  - C1 for the module path and crate of the source file, the target and each importing file.
  - C2 for the imports of the source file, each importing file and an existing target.
- **Completeness of the moved symbol's B1** is judged as for `rename` (see "Rename and delete"). Its unverified
  places are listed in `unverified` and left untouched. Swift dependency answers are separate evidence, not places
  to rewrite.
- **The moved text** is the symbol's lines (see "A symbol's lines" under "Rename and delete"), kept as written
  except for its own path uses (see "Path uses"). The
  source loses the same lines, as `remove_symbol_lines` removes lines.
- **Header lines** are the source file's C2 imports, outside the moved lines, whose names the moved text uses as a
  whole identifier. The planner uses the same identifier boundaries for A2 source-dependency checks: in TypeScript,
  TSX, JavaScript and JSX, `$helper` and `helper` are distinct; combining marks stay in the identifier. Path uses
  already handled by the path rewrite remain excluded from the corresponding checks. Each header keeps its own
  lines from the source file, in source order. In a target in another crate, a `crate::` path is spelled `<lib>::`, as
  the Rust import writer spells it; `use crate as c` is spelled `use <lib> as c`. A Rust source import line selected
  for a header is refused as `a use form the writer does not read` when code other than a visibility precedes `use`
  on it, a same-line attribute included.
- **Swift private dependencies.** Before writing, the move planner checks that each `private` or `fileprivate`
  binding the moved text depends on still resolves to the same accessible binding at the destination. If a binding
  left in another file is inaccessible or the planner cannot establish that it resolves there, refuse the whole
  move (exit 1), name the dependency and destination, and change no file. This applies even within one module.
  Do not widen access or guess from a matching name. A private declaration alone is not a dependency.
  - A2 for the source and existing target, supplemented when needed by A1 by name, identifies candidate IDs only.
    cli's supplied-answer path selects names appearing as exact Swift tokens across the moved A1 lines from the
    supplied symbol lists, including member names and range endpoints, not substrings of longer names. It supplements
    a name with A1 when it has fewer than two IDs and excludes the moved symbol's own ID. It
    passes the separate B1 answers to `plan_move_swift`. Definitions outside the supplied source and existing target,
    or sharing a name with an unresolved candidate, do not retain verified status for this evidence. This wiring
    does not by itself enable live Swift move support.
  - An incomplete dependency answer cannot prove a binding. It does not by itself refuse the move for an unrelated
    declaration. If `NameOnly` is the sole reason for `complete: false`, verified places remain eligible; unverified
    places never supply proof. A stale file or mismatched file hash still stops the move with exit 4.
  - To rule out a private member candidate, require one verified use at the exact source span and one verified,
    distinct definition for the same ID. A competing match at that span still makes the use ambiguous, even if
    the competing answer cannot supply proof. If a required binding remains unresolved or ambiguous, refuse as above.
- **Each importing file** with a C2 import that touches the item gets `import_edits`, from the source's module to
  the target's. A file whose only uses are path uses gets their rewrite and no import edits. For Swift, also cover
  verified uses that previously needed no import because the file was in the source module (see "Swift imports").
- **Path uses.** A verified Rust place outside a `use` line whose name is preceded by a path, such as
  `crate::old::name` or `old::name`, is rewritten in its file. The path is read backwards from the place's start
  column over `ident::` segments on the same line, with no space or comment inside it.
  - When the path, read as the file spells modules (a `crate::` path is `<lib>::` in another crate), is the source's
    module, the path is replaced by the target's module as that file spells it.
  - When its first segment is a name the file binds by a top-level `use` to a module, the path is read with that
    module in place of the first segment, then judged the same way; a match is replaced by the target's full module
    path as the file spells it, so the use line itself is left as it is.
  - A first segment that no top-level `use` binds, such as a module declared with `mod a` in the file, is read as
    relative to the file's module and refused as a relative path.
  - The rest of the line is kept byte for byte; the name and any generic arguments after it are not touched.
  - Refused (exit 1, naming the place): a path that names another module (`a path to another module`), including
    one whose first segment is a crate C1 gave for a file in the move that is not the source module's crate (a
    crate C1 did not give, such as `serde`, cannot be told from a `mod` path and is `a path the writer does not
    read`); a relative
    path (`self::`, `super::` or a leading `::`), a qualified path such as `<T as Trait>::name`, and a path with a
    space or comment inside it (`a path the writer does not read`).
  - Places in the source file and in importing files are both rewritten; a file with path uses and imports gets both
    changes.
  - Path uses inside the moved text that name the source's module, such as a recursive `crate::old::f`, are
    rewritten the same way, as the target file spells modules. So is a `use` line inside the moved text that
    imports the moved symbol from the source's module.
    A `use` line inside the moved text with a relative path (`super::`, `self::` or a leading `::`) is refused as a
    header line with a relative path is, whether or not the moved text uses its bound name. A Python `from .` import
    inside the moved text is also refused as `relative import`. A group `use` (`{...}`) there that imports the moved
    symbol is refused as `a use group in the moved text`.
- **A target that does not exist** is planned by `plan_target_file`, with the header lines as its `lines`. Its file is
  the header lines, then one blank line when there are header lines, then the moved text; with no header lines it is the moved text alone. For Python, cli reads whether the target folder and its sibling
  folders hold `__init__.py` from the disk, inside the root.
- **A target that exists** gets each header line it does not already hold, word for word. Those lines go after its
  last unindented import, or where an import writer places a first import. The moved text goes after the target's
  last line, with one blank line between, in the target's own line endings. A last line with no line ending gets one
  first.
- **Refused in this build** (exit 1), naming the place, before anything is written:
  - a target that is the symbol's own file;
  - a target that already binds the symbol's name, by a declaration (A2) or an import (C2);
  - a verified Python use written with a path, such as `m.name`: Python paths are not rewritten (see "Path uses");
  - a Rust path use that "Path uses" refuses;
  - a name the moved text uses that is a top-level item of the source file (A2), other than the symbol itself; the
    module segments of a path use that "Path uses" rewrites (the `a` in `crate::a::f`) are not names it uses;
  - a target whose extension is another language than the source's (see "A file's language"), checked after A1
    and before Ting is asked anything more, refused (exit 1) as `<target>: expected a <language> file`, where
    `<language>` is the source file's language name;
  - in Rust, a symbol that is not `pub` or `pub(crate)` and has a place outside the target file, since the move
    would hide it from that place. A name-only place counts; a place inside the moved text itself, such as a
    recursive call, does not, since it moves with the symbol. The visibility is read from A1's first line after its
    outer attributes, which refactor's `after_outer_attributes` gives (see "Symbol lines"), with comments left out;
    when a block comment is still open at the line's end, it is read from that text as it stands. For example,
    `#[a] /* c */ pub fn f()`, `#[inline] /* x */ pub fn f`, `/* x */ pub fn f` and
    `pub(/* c */crate) fn f` have public visibility;
  - a header line with a relative path (`super::`, `self::` or a leading `::`, or Python's `from .`);
  - a header line that binds a name the existing target already binds to something else
    (`a different item of the same name`), or that binds only part of what the target already imports from it, since
    the target would then bind a name twice;
  - a glob import at the top level of the source file, since the moved text may use a name it brings in. An indented
    glob, such as one inside `mod tests`, is not read.
- **Exit codes.**
  - `ImportRefusal` and `TargetRefusal` answer exit 1 with `<path>: <Display text>`, the path naming the file the
    refusal came from.
  - Any `UnsupportedLanguage` refusal, and C1's `Unsupported`, answer exit 3 (A23).
  - A C1 or C2 `NotFound` answers exit 1 with Ting's message.
  - A per-file stale answer answers exit 4 (see "Answers" in "Zone promises: ting").
  - A C2 answer with no hash for a file B1 named means the file is gone since B1 answered: stale, exit 4. With no
    imports and a hash, it is a file that imports nothing.
- **Before the first write,** every file the move changes is checked against the root, the walls and kept records,
  as for `rename`.

### Serve over MCP

`ccxiu serve --mcp` speaks JSON-RPC 2.0 over stdio, one message per line, and ends when stdin ends (exit 5 if stdin or
stdout fails). It answers `initialize`, `ping`, `tools/list` and `tools/call`; a message without an id gets no reply.

Tools in [Commands](#commands) take named arguments, including the main arguments, plus `dry_run`.
`xiu_stats` takes `since`. A call answers `content` (the answer's
JSON as text), `structuredContent` (the answer's JSON) and `isError`, true when the answer is not `ok`. `xiu_stats` answers `structuredContent` with the same JSON as `ccxiu stats --json`, and is never `isError`. An unknown tool,
or arguments that fail the command's checks, answer error -32602. Unknown methods answer -32601 and text that is not
JSON answers -32700.

### Savings and stats

See [Tokens saved](#tokens-saved), lines 47–71. The printed number uses commas and includes zero when enabled.
The answer size excludes the count itself (`tokens_saved` in JSON). Created files still receive credit.
A named session tracks absolute paths. Without a plain session each call credits its changed files up to the limit.
Calls writing nothing, finished repeats and writes with all files already credited log `"files":[]` and
`"baseline_tokens":0` and count zero.

Recording needs a known home folder: `HOME`, else `USERPROFILE`, reversed on Windows. The log records
`output_tokens` and `baseline_tokens` separately and uses `folder` for the repository. A link at the log path
stops the write. The current config reader accepts `savings_line` and `moot`. For live TypeScript and TSX moves,
the same reader must also accept the three [TypeScript move policies](#typescript-move-policies). Another key
(including `state`) or an unreadable or unparseable user config means the file is ignored with one stderr warning
unless quiet. This fallback does not apply to the project's `tsconfig.json`.

`stats` sums both logs. A date starts at UTC midnight. Invalid spans exit 2. An empty log gives exit 0.
`repos` is ordered by `tokens_saved`, largest first. Text ends with `next:`.
