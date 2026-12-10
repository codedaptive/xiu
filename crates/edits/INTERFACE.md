# INTERFACE: edits

The public API of the edits crate: what `src/lib.rs` re-exports at the crate root. The rules behind it are in
`crates/edits/SPEC.md`.

## Answer types

```rust
pub enum Outcome { Written, Planned, Refused, Stale, Unavailable }
```
Serializes in lowercase. `Unavailable` is never produced by `edit-file` or `write`.

```rust
pub enum Eol { Lf, Crlf }
```
A label for the answer. Serializes in lowercase.

```rust
pub struct LinesChanged(pub Option<(usize, usize)>);
```
Serializes as `[first, last]`, or `[]` for `None`. Lines are 1-based and inclusive. Its `Default` is `None`.

```rust
pub fn line_span(new_text: &str, start: usize, end: usize) -> LinesChanged
```
The lines of `new_text` that the byte span `[start, end)` touches. An empty span names the line it sits on. Both ends
are clamped to the text. An empty text gives `LinesChanged(None)`.

```rust
pub struct FileEntry {
    pub path: String,
    pub old_hash: Option<String>,
    pub new_hash: Option<String>,
    pub lines_changed: LinesChanged,
    pub eol: Eol,
}
```
One entry of the answer's `files`. Every key is always in the JSON; `None` is null. The crate does not make
`new_hash` set for a written file; the caller does.

```rust
pub struct Answer {
    pub verb: String,
    pub ok: bool,
    pub outcome: Outcome,
    pub files: Vec<FileEntry>,
    pub batch_id: Option<String>,
    pub reason: Option<String>,
    pub candidates: Option<Vec<String>>,
    pub next: String,
    pub tokens_saved: u64,
}
```
The answer, in the field order of `docs/spec/SPEC-xiu-surface.md`, section Answer. Every key is always in the JSON;
`None` is null.

## Requests

```rust
pub enum BaseHash { Hash(String), Absent }
```
Reads from and writes to one plain string: `"absent"` is `Absent`, any other string is `Hash`.

```rust
pub struct EditFileRequest {
    pub path: String,
    pub old_string: String,
    pub new_string: String,
    pub replace_all: bool,          // default false
    pub base_hash: Option<String>,  // default None
    pub dry_run: bool,              // default false
}
```
Deserialize only. A `base_hash` of `"absent"` fails to read, with a message that `absent` is only for `write`. The cli
maps that failure to exit 2.

```rust
pub struct WriteRequest {
    pub path: String,
    pub content: String,
    pub base_hash: Option<BaseHash>, // default None
    pub dry_run: bool,               // default false
}
```
Deserialize only.

## The hash guard

```rust
pub enum GuardDecision {
    Proceed,
    Stale { reason: String },
    Refused { reason: String },
}
```
`Stale` answers with exit 4 and `Refused` with exit 1.

```rust
pub fn check_base_hash(base_hash: Option<&BaseHash>, current_hash: Option<&str>) -> GuardDecision
```
`current_hash` is `None` when the file is missing. The decisions are in the table in `crates/edits/SPEC.md`, section
The hash guard.

## String edit

```rust
pub enum PlanRefusal {
    EmptyOldString,
    NotFound,
    Ambiguous { count: usize },
}
```
Implements `Display`: the one-sentence reason of a refused answer (exit 1).

```rust
pub struct StringEditPlan {
    pub new_text: String,
    pub lines_changed: LinesChanged,
}
```
The file's whole new text and the lines of it that changed.

```rust
pub fn plan_string_edit(
    text: &str,
    old_string: &str,
    new_string: &str,
    replace_all: bool,
) -> Result<StringEditPlan, PlanRefusal>
```
Replaces the exact, non-overlapping occurrences of `old_string` in `text`. `text` must be in one line-ending form.
It does no I/O.
