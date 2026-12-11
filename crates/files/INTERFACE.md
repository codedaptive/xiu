# INTERFACE: files

The public API of the files crate: what `src/lib.rs` re-exports at the crate root, as `files::`.

## Hash

```rust
pub fn hash_bytes(bytes: &[u8]) -> String
pub fn hash_file(path: &Path) -> Result<String, FilesError>
pub fn link_hash(text: &Path) -> String
```
`hash_bytes` gives the SHA-256 in lowercase hex. `hash_file` hashes what `read_current` returns; a missing path is
`Missing`. `link_hash` is the hash a caller passes as `old_hash` to delete or move a symlink: `hash_bytes` of `link:`
and the link's target text as `read_link` gives it. No prefix is added to file hashes, so a regular file whose bytes
are `link:` and that text has the same hash.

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
pub fn check_target(root: &Path, walls: Option<&str>, path: &Path, op: TargetOp) -> Result<(), FilesError>
pub fn resolve_path(root: &Path, walls: Option<&str>, path: &Path, follow: bool) -> Result<PathBuf, FilesError>
pub enum TargetOp { Write, Create, Delete }
pub fn check_walls<S: AsRef<str>>(walls: Option<&str>, paths: &[S]) -> Result<(), FilesError>
pub fn check_new_folders(root: &Path, walls: Option<&str>, path: &Path) -> Result<(), FilesError>
```
Callers pass `root` and `walls`. Files reads no environment: `walls` is the CODETEAM_ZONE_WALLS value the caller passes.

`write_atomic_within`: whole or not at all. It replaces or creates the file and keeps an existing file's permissions.
It follows a symlink at the path and writes its target whole, so the link stays a link and the temp sits beside the
target. A missing parent folder is created one folder at a time, inside the root and walls; a folder at the path is
`Refused` ("is a folder"). On failure the target is unchanged, no temp is left (except after a kill), and only the
folders the call made are removed.

`create_atomic_within`: only for a path where nothing is. Anything already at the path, by lstat (a file, a folder, or
a symlink, whether live, dangling or pointing out of the root or walls), gives `Exists` (exit 1) and nothing changes.
Missing parent folders are created as for `write_atomic_within`, and a failed call removes only the folders it made.
When the link succeeds but the temp cannot be removed, it returns Ok: the target is whole, and the temp stays under its
`.<name>.xiu-tmp-<pid>-<n>` name.

`delete_file_within`: nothing at the path, a missing parent folder included, gives `Missing`; a folder at the path is
`Refused` ("is a folder"). It removes a symlink itself, never its target, so a dangling link or a link to a folder is
removed.

The `_within` forms walk the path's parent folders from the canonical root down, following each folder link, and stop at
the first that settles the answer. A folder link that leads outside the root is `Refused` as outside the root (exit 1),
and nothing beyond it is looked at; a ".." that climbs out of the root is refused the same way, and so is a dangling
link met while the path is outside the root. A folder link that does not resolve (missing, looping or denied) is judged
by its own text, read and not followed: text leading outside the root is refused as outside the root; any other text is
`Refused` "is under a dangling symlink: <link>", the link named as the caller spelled it, relative to the root (`a/gone`
for `a/gone/x.txt` with `a -> d`); "." is dropped. A file among the parent folders is `Refused` ("is under a file, not a
folder"), and a ".." after a file or after a folder that does not exist yet is refused as climbing out of its folder.
Folders that do not exist yet are taken as written. An absolute path is accepted under either spelling of the root, as
given or canonical. A location outside the walls, when walls are given, is `Refused` (exit 1) before anything is
written, created or removed. `write_atomic_within`, which follows a link at the path, also refuses a link target outside
the root or the walls, and refuses a dangling link at the path: as outside the root when its text leads outside the
root, else as "is a dangling symlink". `delete_file_within` answers `Refused`, not `Missing`, for those.
`write_atomic_within` and `create_atomic_within` refuse a missing parent folder that lies outside the walls (a folder
above a wall) before making any folder. `delete_file_within` walls-checks the link's own path. A refusal for a path
outside the root names it relative to the root, or else to the canonical root, when it is absolute under either. `Disk`
(exit 5) is left for a real disk failure.

`check_target(root, walls, path, op)` answers exactly as the `_within` form `op` names would before it writes (`Write`
is `write_atomic_within`, `Create` is `create_atomic_within`, `Delete` is `delete_file_within`), and writes, creates and
removes nothing. It gives the same `Refused` with the same path and reason, `Exists` for a Create onto anything at the
path, `Missing` for a Delete of nothing, and `Ok` where the form would write, a missing parent folder inside the walls
included. It answers `Disk` only for a root that cannot be canonicalised, or a link or metadata that cannot be read; a
disk failure during the write itself is the one answer it cannot predict.

`resolve_path(root, walls, path, follow)` gives where a `_within` form would act for `path`, and writes, creates and
removes nothing. Without `follow`, a symlink at the path answers its own location, as `delete_file_within` and
`check_target`'s `Delete` see it; with `follow` it answers the link's target, which must pass the same checks; a target
that does not resolve (missing, looping or denied) is `Refused` as "is a dangling symlink", or as outside the root when
the link's text leads outside it, and `Disk` on `path` only when the link's text cannot be read. It gives the same
`Refused` as the `_within` forms and `check_target` for a path outside the root (an outward folder link answers outside
the root before anything beyond it, and so does climbing out of the root with ".."), outside the walls, or under a
dangling symlink whose text stays inside the root, and `Disk` on `root` when it cannot be canonicalised. It checks
nothing about what is at the resolved location: a folder or a file among the parents is not refused here;
`check_target` does that.

`check_new_folders(root, walls, path)` answers whether the parent folders a write to `path` would make lie inside the
walls, and writes nothing. `path` is resolved as a Move destination is (a link at the path is not followed), so a path
outside the root (an outward folder link first), outside the walls, climbing with ".." after a file or a missing folder,
or under a dangling symlink whose text stays inside the root is refused as the `_within` forms refuse it. A root that
cannot be canonicalised is a Disk error on the root. When the shallowest folder to make lies outside the walls, the
answer is `Refused` naming `path`, with check_walls' reason (`outside the zone walls: <folder>`). The answer is Ok when
no folder is missing, when every folder to make lies inside the walls, or when a parent is a file or a symlink (the
write itself refuses that). A parent that cannot be read for another reason is a Disk error naming `path`.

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
pub struct Kept { pub batch_id: String, pub paths: Vec<PathBuf>, pub sides: Vec<KeptSide> }
pub struct KeptSide { pub path: PathBuf, pub link: bool, pub op: KeptOp }
pub enum KeptOp { Delete, MoveSource, MoveDestination, Write }
pub struct RecoveryReport { pub recovered: Vec<Recovered>, pub kept: Vec<Kept>, pub stopped: Option<FilesError> }
impl Kept {
    pub fn new(batch_id: impl Into<String>, paths: Vec<PathBuf>) -> Self
    pub fn with_sides(batch_id: impl Into<String>, paths: Vec<PathBuf>, sides: Vec<KeptSide>) -> Self
}
impl RecoveryReport { pub fn new(recovered: Vec<Recovered>, kept: Vec<Kept>, stopped: Option<FilesError>) -> Self }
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
pub fn done_changes(root: &Path, canonical: &[u8]) -> Result<Option<Vec<FileChange>>, FilesError>
pub fn done_changes_within(
    root: &Path, walls: Option<&str>, batch_id: &str,
) -> Result<Option<Vec<FileChange>>, FilesError>
```
Paths are relative to `root`. `old_hash` is the hash the path must have now; `None` means it must be absent, and only a
`Write` takes `None`. To delete or move a symlink, pass `old_hash = files::link_hash(read_link text)`; the target is
never read, and a dangling link counts as present. An `old_hash` is checked against what lstat finds at the path: a
symlink gives `link_hash` of its target text, a regular file the hash of its bytes; if they differ it is `Stale`, and
if a regular file's bytes match it is that file, taken and undone as that file. `Write` writes
through a link, with the hash of the target's bytes. In the `_within` forms a Delete or Move is read at the link's own
location.
The batch id is `hash_bytes(canonical)`. `already_done` is true when nothing needed changing.

The paragraphs below name `apply_batch_within`, `undo_batch_within` and `recover_within`; the walled checks are under
"The `_within` batch forms".

`apply_batch_within` first checks every item against the disk, before it writes anything:
- a path whose hash is not `old_hash` is `Stale`;
- a Move or Delete of an absent path is `Stale`, or `Missing` when its `old_hash` is `None`;
- a Move onto an existing path is `Exists`;
- a path named twice in the batch is `Refused`.

It then writes the record `.xiu/batches/<batch_id>.json` as `pending` (`.xiu/.gitignore` holds `*`), writes each item
atomically, and sets the record to `done`. The done record is kept as the undo receipt. When an item fails,
`apply_batch_within` puts back what the batch wrote, then removes the empty folders the batch made, deepest first, and
drops the record. A folder that already existed, or that is no longer empty, stays. If the put-back fails, the record
stays `pending` and the next recovery restores the files but removes no folders. A repeat of a done batch whose files
are all still at their new hashes writes nothing and gives `already_done: true`. In the `_within` forms the repeat
check reads each recorded file through its symlink, after holding it to the root and walls: a link out of the root or
walls, or a dangling link, is `Refused` before that file is read, and nothing is written; a side recorded as a
link is looked at, never followed, so a dangling one counts as present. `done_changes` reads
each file as written. `plan_batch_within` and `apply_batch_within` answer a repeat with the caller's items' changes.
`done_changes(root, canonical)` lists the done record's changes (a Move as source then destination), or `None`.

`done_changes_within(root, walls, batch_id)` answers like `done_changes`: the done record's changes in record order (a
Move as source then destination), or `None` when there is no done record or a file no longer holds what the batch left.
The record is read from `.xiu/batches` held to the root. Every file it names is resolved against the root, then the
walls, before any is read or hashed: a file side through its symlink, a link side at its own location. A path outside
the root or walls, or one through an outward or dangling link, is `Refused` (exit 1), even when an earlier file would
already have answered `None`. Errors name paths relative to `root`. `done_changes` stays until cli moves to this.

`undo_batch_within` restores a `done` batch. A file at neither its new hash nor its old hash is `Stale`, and nothing is
touched. A file already at its old hash is skipped, so undo is safe to repeat. An unknown id, or a `pending` batch, is
`Refused`. In the `_within` forms each file is read through its symlink, after holding it to the root and walls: a link
out of the root or walls, or a dangling link, is `Refused` before anything is touched. Putting a file back still removes
only the link itself. A side that was a symlink is put back as a link with its recorded text, never as a regular file
and never by reading through it. The record's `link` field makes the side a link side: lstat finds what is at the path,
and a symlink gives `link_hash` of its own text, taken without following it, so a dangling link counts as present;
a regular file there is `Stale`. A side with no `link` field is hashed by its bytes. Off Unix, an undo that would put
back a link is `Refused` before any step.

`recover_within` undoes every `pending` record left by a kill. It removes the `.<name>.xiu-tmp-*` files beside every
path a record names, deletes the record, and returns `Recovered { batch_id, action: Undone, files }`. In the `_within`
forms every sweep location is resolved against the root and walls before any of that record's temps is removed; a
refusal there stops recovery and keeps the record. A file at neither side is `Refused`, and that batch's record is
kept. A record that does not parse, or whose write or delete names a destination, is refused as unreadable (`Refused`,
exit 1, record kept); only a move may name a destination. No batch function recovers first.

Recovery stops at the first record it cannot recover. The report (`recover_within` and `plan_recovery_within`) lists
the records undone (or planned) before the stop, and `stopped` holds the stop: `Refused` or `Missing` (exit 1), or
`Disk` (exit 5). Its path is relative to the root, and a refusal names the record. A pending record that does not parse
stops recovery before anything is undone, because every record is parsed first.

In the `_within` forms with walls, a record is kept whole and listed in `kept` only when it names a path or Move
destination outside the walls and every one of its paths resolves inside the root. Nothing of a kept record is
restored, swept or deleted, and its record file stays. `RecoveryReport.kept` lists kept records in the order of their
record file names (`BATCHID.json`, sorted); within a record, its outside paths in the order its files list them.
`Kept.sides` lists every side of the kept record, the sides inside the walls included, in the order the record's files
list them: one `KeptSide` per write and delete, and two per move (`MoveSource`, then `MoveDestination`). Each side has
its root-relative `path`, `link` (true when the record file names a link; a move's destination inherits it) and `op`.
`KeptOp` serialises in snake_case: `delete`, `move_source`, `move_destination`, `write`. `Kept::with_sides(batch_id,
paths, sides)`, which recovery uses, and `RecoveryReport::new(recovered, kept, stopped)` build the values field for
field, so a caller outside the crate can make them, for instance in a test. `Kept::new(batch_id, paths)` builds a
`Kept` for a test, with empty `sides`.
Recovery goes on to the next record. A record with a path outside the root, or an unreadable record, is `Refused`,
not kept.
`kept` is empty without walls. Off Unix, a link record that is not kept is planned before any
record is recovered, so its refusal stops recovery first, and `kept` is filled before that stop.

Every `plan_*` function returns the same answer as its writing twin and writes nothing. `plan_batch_within` returns the
answer `apply_batch_within` would give, refusals included; a dry run refuses what the real run refuses.

The `_within` batch forms: `apply_batch_within` and `plan_batch_within` resolve every item path (and the file a symlink
at a written path reaches), and check every Move destination at its own location, never followed, against the root and
walls before any record or file is read, so a batch refused there writes nothing and leaves no record. Anything already
at a destination, a symlink included, is `Exists`. `apply_batch_within` and `plan_batch_within` also refuse, before any
record is written, a folder a Write or Move would make above the walls, and a path under a file (`is under a file, not a
folder`), with the same path and reason. A Move's source and a Delete remove a link itself. A Move of a link makes a
link with the same text at the destination, checked at its own location. The undo and recovery `_within` forms check
every file a record names, and read each file side through its symlink held to the root and walls (a link out of either,
or a dangling link, is `Refused`), before touching any, and check every side for any folder it would make above the
walls and for a file among its parents. One refusal refuses the whole undo, or stops recovery at that record, with
nothing of it changed. A side recorded as a link is checked at its own location only.
Recovery checks every sweep location, including the file a symlink at a recorded path resolves to, before removing any
temp; a missing file, or a link left dangling by the undo itself, is swept at its own location only, and so is a record
entry that is a link. A recorded path that is a dangling link before the undo, and is not recorded as a link, is
`Refused` by the undo, before any sweep.

`.xiu` rule: Xiu's own bookkeeping under `.xiu/` (batch records and `.xiu/.gitignore`) is held to the repository root,
not to the zone walls. A path the caller names is never exempt. In the `_within` forms, `.xiu` and `.xiu/batches` must
resolve inside the root for every write, read and delete of a record. A `.xiu` symlink out of the root, or a dangling
one, refuses the batch, undo, plan or recovery (exit 1), and nothing is created, read or restored from outside. A
record file that is itself a symlink is refused, never followed, and stops recovery before anything is undone.

Error paths: every path in an error that a batch, undo or recovery function returns (the `_within` and `plan_*_within`
forms too), that a report's `stopped` holds, or that `done_changes` or `done_changes_within` returns is relative to
`root`, written with `/` separators on every platform, including `Disk`, an item that fails while writing, and a record
that is unknown or does not parse (`.xiu/batches/<id>.json`). A record refused for its content (bad hex, a stray
destination) names the path of the file entry in it. A path outside `root` is given as it is.

Batch paths: an item's `path` or a Move's `destination` that is absolute, has a `..` component, or names no file (empty,
or only `.`) is `Refused` with the path as given, before anything is read or written; no record is made. `.` components
elsewhere are accepted. Undo and recovery refuse a record holding such a path or destination and leave it as it is.

Record JSON: `{"batch_id","state":"pending"|"done","files":[{"op":"write"|"move"|"delete","path","destination",
"old_content" (lowercase hex, or null when absent),"old_hash","new_hash","link"?}]}`. `null` means absent. A move's
record holds its source side (`new_hash` null). Only a move's record holds a `destination`. `link` is the link's target
text as `read_link` gives it. It appears only for a Delete or Move of a symlink, where `old_content` is null, `old_hash`
is `link_hash` of `link`, and `new_hash` is null. It is left out when absent, and a record without it reads as not a
link. A link on a write, a link with `old_content`, or an empty link makes the record unreadable.

`XIU_TEST_STOP_AFTER=<n>` (tests only): `apply_batch_within` exits the process with status 9 right after the n-th item
is written, leaving the record `pending`. If it is unset, zero or not a number, it has no effect.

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
    Exists { path: PathBuf, folder: bool },
    Missing { path: PathBuf },
    Stale { path: PathBuf, expected: Option<String>, found: Option<String> },
    Refused { path: PathBuf, reason: String },
}
```
`FilesError::exists(path)` builds `Exists { path, folder: false }`; `FilesError::exists_folder(path)` builds
`Exists { path, folder: true }` for a folder at a Create or batch Move destination (a symlink to a folder is not one).
Display is "PATH already exists" when `folder` is false and "PATH already exists as a folder" when it is true.

`FilesError::is_outside_root(&self) -> bool` is true for a `Refused` whose reason starts with `outside the repository
root: ` (the reason the `_within` forms, `check_target` and `resolve_path` give for a path outside the root, followed by
the path relative to the root, or else to the canonical root, when it is absolute under it, else as given; either way
with "/" separators and "." parts dropped unless the path climbs or is absolute (on Windows an absolute path outside the
root keeps its "\" separators)), and false for every other error, including every other `Refused`.

`FilesError::refused(path, reason)` builds `Refused { path, reason }`.

`Disk` means the disk or file system failed (cli exit 5). `Exists` maps to exit 1. `Missing` is exit 1, refused, with
the path in the reason (its Display names the path). `Stale` is a file whose hash is not the one given (exit 4); `None`
means absent. `Refused` is a call refused (exit 1). This includes a path outside the root or the walls, a dangling
symlink (but a dangling link that a batch deletes or moves counts as present), a link out of the root or walls read
by a repeat or undo, and a batch path or recorded path that is absolute, has `..`, or names no file. Off Unix, it also
covers a batch that deletes or moves a link, and an undo or recovery that would put back a link. A refused batch, undo
or record is left unchanged, and records recovery undid before the refusal stay undone and are listed in the report.
