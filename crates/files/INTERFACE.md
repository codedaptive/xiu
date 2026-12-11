# INTERFACE: files

The public API of the files crate: what `src/lib.rs` re-exports at the crate root, as `files::`.

## Hash

```rust
pub fn hash_bytes(bytes: &[u8]) -> String
pub fn hash_file(path: &Path) -> Result<String, FilesError>
```
`hash_bytes` gives the SHA-256 in lowercase hex. `hash_file` hashes what `read_current` returns; a missing path is
`Missing`.

## Reads

```rust
pub fn read_current(path: &Path) -> Result<Option<Vec<u8>>, FilesError>
```
`read_current` gives the file's bytes as they are now. A missing path gives `None`; any other read failure, a folder
for one, is `Disk` with action "read".

## Writes

```rust
pub fn write_atomic_within(root: &Path, walls: Option<&str>, path: &Path, bytes: &[u8]) -> Result<(), FilesError>
pub fn create_atomic_within(root: &Path, walls: Option<&str>, path: &Path, bytes: &[u8]) -> Result<(), FilesError>
pub fn delete_file_within(root: &Path, walls: Option<&str>, path: &Path) -> Result<(), FilesError>
pub fn check_walls<S: AsRef<str>>(walls: Option<&str>, paths: &[S]) -> Result<(), FilesError>

// Deprecated: use `<name>_within`; removed once edits, cli and refactor have moved.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), FilesError>
pub fn create_atomic(path: &Path, bytes: &[u8]) -> Result<(), FilesError>
pub fn delete_file(path: &Path) -> Result<(), FilesError>
```
New callers use the `_within` forms, with `root` and `walls` from the caller. Files reads no environment: `walls` is the
CODETEAM_ZONE_WALLS value the caller passes.

`write_atomic_within`: whole or not at all. It replaces or creates the file and keeps an existing file's permissions.
It follows a symlink at the path and writes its target whole, so the link stays a link and the temp sits beside the
target. The deprecated `write_atomic` still replaces a symlink with a regular file. On failure the target is
unchanged and no temp is left, except after a kill.

`create_atomic_within`: only for a path that does not exist; an existing path, or a symlink to one, gives `Exists` and
nothing changes. When the link succeeds but the temp cannot be removed, it returns Ok: the target is whole, and the
temp stays under its `.<name>.xiu-tmp-<pid>-<n>` name.

`delete_file_within`: a missing path gives `Missing`. It removes a symlink itself, never its target.

The `_within` forms canonicalise the root and the path's whole parent chain. A location or link target outside the
root, or outside the walls when walls are given, is `Refused` (exit 1) before anything is written or removed.
`write_atomic_within` and `create_atomic_within` also refuse a dangling link at the path. All three refuse a path with
a dangling symlink anywhere in its parent folders, and `delete_file_within` answers `Refused`, not `Missing`, for a
path under a dangling folder link. `delete_file_within` walls-checks the link's own path. A refusal for a path
outside the root names it relative to the root when it is absolute under it.

`check_walls(walls, paths)`: `None` or an empty `walls` means no walls. The first path inside no wall is `Refused`,
reason `outside the zone walls: <path>`. `/` is a separator everywhere, `\` only on Windows.

## Batches

```rust
pub enum BatchItem {
    Write { path: PathBuf, old_hash: Option<String>, bytes: Vec<u8> },
    Move { path: PathBuf, destination: PathBuf, old_hash: Option<String> },
    Delete { path: PathBuf, old_hash: Option<String> },
}
pub struct BatchOutcome { pub batch_id: String, pub files: Vec<FileChange>, pub already_done: bool }
pub struct Recovered { pub batch_id: String, pub action: RecoveryAction, pub files: Vec<PathBuf> }
pub enum RecoveryAction { Undone }
pub struct RecoveryReport { pub recovered: Vec<Recovered>, pub stopped: Option<FilesError> }
pub fn plan_batch_within(
    root: &Path, walls: Option<&str>, canonical: &[u8], items: &[BatchItem],
) -> Result<BatchOutcome, FilesError>
pub fn apply_batch_within(
    root: &Path, walls: Option<&str>, canonical: &[u8], items: &[BatchItem],
) -> Result<BatchOutcome, FilesError>
pub fn plan_undo_within(root: &Path, walls: Option<&str>, batch_id: &str) -> Result<BatchOutcome, FilesError>
pub fn undo_batch_within(root: &Path, walls: Option<&str>, batch_id: &str) -> Result<BatchOutcome, FilesError>
pub fn plan_recovery_within(root: &Path, walls: Option<&str>) -> RecoveryReport
pub fn recover_within(root: &Path, walls: Option<&str>) -> RecoveryReport
pub fn plan_recovery_report(root: &Path) -> RecoveryReport
pub fn recover_report(root: &Path) -> RecoveryReport
pub fn done_changes(root: &Path, canonical: &[u8]) -> Result<Option<Vec<FileChange>>, FilesError>

// Deprecated: use `<name>_within`; removed once edits, cli and refactor have moved.
pub fn plan_batch(root: &Path, canonical: &[u8], items: &[BatchItem]) -> Result<BatchOutcome, FilesError>
pub fn apply_batch(root: &Path, canonical: &[u8], items: &[BatchItem]) -> Result<BatchOutcome, FilesError>
pub fn plan_undo(root: &Path, batch_id: &str) -> Result<BatchOutcome, FilesError>
pub fn undo_batch(root: &Path, batch_id: &str) -> Result<BatchOutcome, FilesError>
pub fn plan_recovery(root: &Path) -> Result<Vec<Recovered>, FilesError>
pub fn recover(root: &Path) -> Result<Vec<Recovered>, FilesError>
```
Paths are relative to `root`. `old_hash` is the hash the path must have now; `None` means it must be absent, and only a
`Write` takes `None`. The batch id is `hash_bytes(canonical)`. `already_done` is true when nothing needed changing.

The paragraphs below say `apply_batch`, `undo_batch` and `recover`; each `_within` form behaves the same and adds the
checks under "The `_within` batch forms".

`apply_batch` first checks every item against the disk, before it writes anything:
- a path whose hash is not `old_hash` is `Stale`;
- a Move or Delete of an absent path is `Stale`, or `Missing` when its `old_hash` is `None`;
- a Move onto an existing path is `Exists`;
- a path named twice in the batch is `Refused`.

It then writes the record `.xiu/batches/<batch_id>.json` as `pending` (`.xiu/.gitignore` holds `*`), writes each item
atomically, and sets the record to `done`. The done record is kept as the undo receipt. If an item fails, the files
written so far are restored and the record is deleted; if that restore also fails, the record stays `pending` and the
next `recover` undoes it. A repeat of a done batch whose files are all still at their new hashes writes nothing and
gives `already_done: true`. `plan_batch` and `apply_batch` answer a repeat with the caller's items' changes.
`done_changes(root, canonical)` lists the done record's changes (a Move as source then destination), or `None`.

`undo_batch` restores a `done` batch. A file at neither its new hash nor its old hash is `Stale`, and nothing is
touched. A file already at its old hash is skipped, so undo is safe to repeat. An unknown id, or a `pending` batch, is
`Refused`.

`recover` undoes every `pending` record left by a kill. It removes the `.<name>.xiu-tmp-*` files beside every path a
record names, deletes the record, and returns `Recovered { batch_id, action: Undone, files }`. In the `_within` forms
every sweep location is resolved against the root and walls before any of that record's temps is removed; a refusal
there stops recovery and keeps the record. A file at neither side is `Refused`, and that batch's record is kept. A
record that does not parse, or whose write or delete names a destination, is refused as unreadable (`Refused`, exit 1,
record kept); only a move may name a destination. No batch function recovers first.

Recovery stops at the first record it cannot recover. The report (`recover_within`, `recover_report`, and their
`plan_` twins) lists the records undone (or planned) before the stop, and `stopped` holds the stop: `Refused` or
`Missing` (exit 1), or `Disk` (exit 5). Its path is relative to the root, and a refusal names the record. A pending
record that does not parse stops recovery before anything is undone, because every record is parsed first. The
deprecated `recover` and `plan_recovery` return the stop as the `Err` and drop the report's list.

Every `plan_*` function returns the same answer as its writing twin and writes nothing.

The `_within` batch forms: `apply_batch_within` and `plan_batch_within` resolve every item path and Move destination
(and the file a symlink there reaches) against the root and walls before any record or file is read, so a refused
batch writes nothing and leaves no record. A Move's source and a Delete remove a link itself. The undo and recovery
`_within` forms check every file a record names before touching any. Recovery checks every sweep location, including the
file a symlink at a recorded path resolves to, before removing any temp; a missing file or dangling link is swept at its
own location only.

`.xiu` rule: Xiu's own bookkeeping under `.xiu/` (batch records and `.xiu/.gitignore`) is held to the repository root,
not to the zone walls. A path the caller names is never exempt. In the `_within` forms, `.xiu` and `.xiu/batches` must
resolve inside the root for every write, read and delete of a record. A `.xiu` symlink out of the root, or a dangling
one, refuses the batch, undo, plan or recovery (exit 1), and nothing is created, read or restored from outside. A
record file that is itself a symlink is refused, never followed, and stops recovery before anything is undone. The
deprecated unfenced forms keep their behaviour and do not check this.

Error paths: every path in an error that a batch, undo or recovery function returns (the `_within`, `_report` and
`plan_*` forms too), that a report's `stopped` holds, or that `done_changes` returns is relative to `root`, written with
`/` separators on every platform, including `Disk`, an item that fails while writing, and a record that is unknown or
does not parse (`.xiu/batches/<id>.json`). A record refused for its content (bad hex, a stray destination) names the
path of the file entry in it. A path outside `root` is given as it is.

Batch paths: an item's `path` or a Move's `destination` that is absolute, has a `..` component, or names no file (empty,
or only `.`) is `Refused` with the path as given, before anything is read or written; no record is made. `.` components
elsewhere are accepted. Undo and recovery refuse a record holding such a path or destination and leave it as it is.

Record JSON: `{"batch_id","state":"pending"|"done","files":[{"op":"write"|"move"|"delete","path","destination",
"old_content" (lowercase hex, or null when absent),"old_hash","new_hash"}]}`. `null` means absent. A move's record holds
its source side (`new_hash` null). Only a move's record holds a `destination`.

`XIU_TEST_STOP_AFTER=<n>` (tests only): `apply_batch` exits the process with status 9 right after the n-th item is
written, leaving the record `pending`. If it is unset, zero or not a number, it has no effect.

## Line endings

```rust
pub enum Eol { Lf, Crlf }
pub fn detect_eol(text: &str) -> Eol
pub fn to_eol(text: &str, eol: Eol) -> String
```
`Eol` serialises as "lf" / "crlf"; `as_str()` gives the same. `detect_eol` reads the first line break, and gives `Lf`
when there is none. `to_eol` turns every CRLF and LF into `eol` and leaves a lone CR alone.

Matching across line endings: convert the old and new text with `to_eol(text, detect_eol(file_text))`, then match
exactly.

## Errors

```rust
pub enum FilesError {
    Disk { path: PathBuf, action: &'static str, source: std::io::Error },
    Exists { path: PathBuf },
    Missing { path: PathBuf },
    Stale { path: PathBuf, expected: Option<String>, found: Option<String> },
    Refused { path: PathBuf, reason: String },
}
```
`Disk` means the disk or file system failed (cli exit 5). `Exists` maps to exit 1. `Missing` is exit 1, refused, with
the path in the reason (its Display names the path). `Stale` is a file whose hash is not the one given (exit 4); `None`
means absent. `Refused` is a call refused (exit 1). This includes a path outside the root or the walls, a dangling
symlink, and a batch path or recorded path that is absolute, has `..`, or names no file. A refused batch, undo or
record is left unchanged, and records recovery undid before the refusal stay undone and are listed in the report.
