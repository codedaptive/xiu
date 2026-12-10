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
}
```
`Disk` means the disk or file system failed (cli exit 5). `Exists` maps to exit 1. `Missing` is exit 1, refused, with
the path in the reason (its Display names the path).
