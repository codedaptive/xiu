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
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), FilesError>
pub fn create_atomic(path: &Path, bytes: &[u8]) -> Result<(), FilesError>
pub fn delete_file(path: &Path) -> Result<(), FilesError>
```
`write_atomic`: whole or not at all. It replaces or creates the file and keeps an existing file's permissions. A
symlink is replaced by a regular file. On failure the target is unchanged and no temp is left, except after a kill.

`create_atomic`: only for a path that does not exist; an existing path gives `Exists` and nothing changes.
When the link succeeds but the temp cannot be removed, it returns Ok: the target is whole, and the temp stays under its
`.<name>.xiu-tmp-<pid>-<n>` name.

`delete_file`: a missing path gives `Missing`.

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
pub fn plan_batch(root: &Path, canonical: &[u8], items: &[BatchItem]) -> Result<BatchOutcome, FilesError>
pub fn apply_batch(root: &Path, canonical: &[u8], items: &[BatchItem]) -> Result<BatchOutcome, FilesError>
pub fn plan_undo(root: &Path, batch_id: &str) -> Result<BatchOutcome, FilesError>
pub fn undo_batch(root: &Path, batch_id: &str) -> Result<BatchOutcome, FilesError>
pub fn plan_recovery(root: &Path) -> Result<Vec<Recovered>, FilesError>
pub fn recover(root: &Path) -> Result<Vec<Recovered>, FilesError>
```
Paths are relative to `root`. `old_hash` is the hash the path must have now; `None` means it must be absent, and only a
`Write` takes `None`. The batch id is `hash_bytes(canonical)`. `already_done` is true when nothing needed changing.

`apply_batch` first checks every item against the disk, before it writes anything:
- a path whose hash is not `old_hash` is `Stale`;
- a Move or Delete of an absent path is `Stale`, or `Missing` when its `old_hash` is `None`;
- a Move onto an existing path is `Exists`;
- a path named twice in the batch is `Refused`.

It then writes the record `.xiu/batches/<batch_id>.json` as `pending` (`.xiu/.gitignore` holds `*`), writes each item
atomically, and sets the record to `done`. The done record is kept as the undo receipt. If an item fails, the files
written so far are restored and the record is deleted; if that restore also fails, the record stays `pending` and the
next `recover` undoes it. A repeat of a done batch whose files are all still at their new hashes writes nothing and
gives `already_done: true`.

`undo_batch` restores a `done` batch. A file at neither its new hash nor its old hash is `Stale`, and nothing is
touched. A file already at its old hash is skipped, so undo is safe to repeat. An unknown id, or a `pending` batch, is
`Refused`.

`recover` undoes every `pending` record left by a kill. It removes the `.<name>.xiu-tmp-*` files beside its files,
deletes the record, and returns `Recovered { batch_id, action: Undone, files }`. A file at neither side is `Refused`,
and that batch's record is kept. `apply_batch` and `undo_batch` do not recover first: the cli calls `recover`, or
`plan_recovery` under `--dry-run`, at the start of every call.

Every `plan_*` function returns the same answer as its writing twin and writes nothing.

Error paths: every path in an error that `apply_batch`, `plan_batch`, `undo_batch`, `plan_undo`, `recover` or
`plan_recovery` returns is relative to `root`, including `Disk`, an item that fails while writing, and a record that is
unknown or unreadable (`.xiu/batches/<id>.json`). A path outside `root` is given as it is.

Batch paths: an item's `path` or a Move's `destination` that is absolute, has a `..` component, or names no file (empty,
or only `.`) is `Refused` with the path as given, before anything is read or written; no record is made. `.` components
elsewhere are accepted. Undo and recovery refuse a record holding such a path or destination and leave it as it is.

Record JSON: `{"batch_id","state":"pending"|"done","files":[{"op":"write"|"move"|"delete","path","destination",
"old_content" (lowercase hex, or null when absent),"old_hash","new_hash"}]}`. `null` means absent. A move's record holds
its source side (`new_hash` null).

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
means absent. `Refused` is a call refused (exit 1). This includes a batch path or recorded path that is absolute, has
`..`, or names no file. A refused batch, undo or record is left unchanged, and records `recover` undid before the
refusal stay undone.
