# INTERFACE: edits

The public API of the edits crate: what `src/lib.rs` re-exports at the crate root. The rules behind it are in
`crates/edits/SPEC.md`.

## Answer field types

```rust
pub enum Outcome { Written, Planned, Refused, Stale, Unavailable }
```
Serializes in lowercase. `Unavailable` is never produced by `edit-file` or `write`.

```rust
pub enum Eol { Lf, Crlf }
```
The line ending a `FileEntry` reports. Serializes in lowercase.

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
One file's entry in the answer's `files` (the answer itself is cli's). Every key is always in the JSON; `None` is null.
The type does not force `new_hash` to be set; `plan_edit_file`, `plan_write` and `plan_edit_symbol` set it in the entry
they plan.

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
maps that failure to exit 2. The same holds on `edit` (`EditSymbolRequest`).

```rust
pub struct EditSymbolRequest {
    pub symbol: String,
    pub old_source: String,
    pub new_source: String,
    pub base_hash: Option<String>,  // default None
    pub dry_run: bool,              // default false
}
```
Deserialize only. A `base_hash` of `"absent"` fails to read, as on `EditFileRequest`; the cli maps that to exit 2.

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

## Reading, planning and applying a file change

```rust
pub fn plan_edit_file(
    repo: &Path,
    path: &str,
    request: &EditFileRequest,
    current: Option<&[u8]>,
    ting: &dyn TingClient,
) -> Result<PlannedWrite, FileRefusal>

pub fn plan_write(
    repo: &Path,
    path: &str,
    request: &WriteRequest,
    current: Option<&[u8]>,
    ting: &dyn TingClient,
) -> Result<PlannedWrite, FileRefusal>
```
Both work out the change on the bytes `files::read_current` returned (`current`) and write nothing. `path` is the
repo-relative path as the answer names it. They check the hash guard first, put the text in the file's own line ending,
then run Ting's parse check (A3 in `docs/spec/SPEC-ting-xiu.md`, section Part A). Content that would not parse is
refused. When the check was not run, its note goes in `PlannedWrite.note`. The rules are in `crates/edits/SPEC.md`,
section Reading, planning and applying.

```rust
pub struct PlannedWrite {
    pub entry: FileEntry,
    pub bytes: Vec<u8>,
    pub old_chars: u64,
    pub create: bool,
    pub note: Option<String>,
}
```
A change worked out and not yet written: the `FileEntry` for the file, the whole new bytes, whether the write must
create the file (`write` with base_hash `absent`), and the parse check's note when the check was not run. `old_chars`
is the file's character count before the change (UTF-8, each invalid sequence counted as one character), 0 when it did
not exist. It is the tokens-saved baseline.

```rust
pub struct FileRefusal {
    pub outcome: Outcome,
    pub reason: String,
}
```
Why a plan wrote nothing: `outcome` is `Refused` (exit 1) or `Stale` (exit 4), and `reason` is the one-sentence reason.

```rust
pub fn apply(
    repo: &Path,
    target: &Path,
    plan: &PlannedWrite,
    ting: &dyn TingClient,
) -> Result<Applied, files::FilesError>
```
`apply_within` with no walls: the write is held to the repository root, and a symlink at `target` is written through to
its target (a create plan answers `Exists` for a live link). A target or a link's target outside the root, or a dangling
link, is `Refused`; nothing is written and Ting is not told.

```rust
pub fn apply_within(
    repo: &Path,
    walls: Option<&str>,
    target: &Path,
    plan: &PlannedWrite,
    ting: &dyn TingClient,
) -> Result<Applied, files::FilesError>
```
Writes the plan whole inside `repo` and, when `walls` (the caller's CODETEAM_ZONE_WALLS value) is given, inside the zone
walls, then tells Ting (A4). A symlink at `target` is written through, so the link stays a link. A target or a link's
target outside the root or the walls, or a dangling link, is `Refused` with nothing written and Ting not told; `Exists`
when `create` found a file. Any other failed write comes back as the `FilesError` and Ting is not told. A failure to
tell Ting never fails the write: the write stands, the outcome is written, `ting_told` is false and `note` says why.

```rust
pub struct Applied {
    pub note: Option<String>,
    pub ting_told: bool,
}
```
What `apply_within` (and so `apply`) did after a good write. `note` joins the plan's parse-check note and the note on telling Ting (`None` when
there is neither). `ting_told` is whether Ting took the change.

```rust
pub fn tell_ting(ting: &dyn TingClient, repo: &Path, paths: &[&str]) -> Option<String>
```
Tells Ting that `paths` (relative to `repo`) changed, in one A4 call. `None`: Ting took every change, or `paths` is
empty (then Ting is not asked). `Some(note)`: Ting was not told, and the note says why: part A not answered, Ting's
error, or each refused path as "Ting refused <path>: <reason>" joined by "; ". `apply_within` calls it with its one path.
A failure to tell Ting never fails a write.

```rust
pub trait TingClient {
    fn answers(&self, part: Part) -> bool;
    fn symbol(&self, repo: &Path, id_or_name: &str) -> Result<SymbolAnswer, TingError>;
    fn parse_check(&self, repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError>;
    fn changed(&self, repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError>;
}

pub struct LiveTing;
```
What the planners and `apply_within` ask of Ting: whether it answers a part, the place and source of one symbol (A1), the
parse check, and the notice that files changed. `symbol` is required: every client implements it.
`edit` answers unavailable when the client's `symbol` returns `Err(TingError::NotAvailable)`. `LiveTing` is the implementation over
`ting::answers`, `ting::symbol`, `ting::parse_check` and `ting::changed`, which run the installed `ccting`. Tests give their own implementation.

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

## Symbol edit

```rust
pub enum SymbolRefusal {
    OldSourceNotFound,
    SpanOutsideText,
    SpanMismatch,
}
```
Implements `Display`: the one-sentence reason of a refused answer. The cli maps `OldSourceNotFound` to exit 1 (refused)
and `SpanOutsideText` and `SpanMismatch` to exit 4 (stale).

```rust
pub fn plan_symbol_edit(
    text: &str,
    start_line: usize,
    start_byte: usize,
    end_byte: usize,
    old_source: &str,
    new_source: &str,
) -> Result<StringEditPlan, SymbolRefusal>
```
Replaces `text[start_byte..end_byte]` with `new_source`; every byte outside is unchanged. `text` is the on-disk text. The
offsets and the 1-based `start_line` are Ting's over it, unconverted (CRLF is two bytes). `old_source` and `new_source`
are in the file's own line endings. Refused when the span is outside the text (`SpanOutsideText`), is not on character
boundaries or does not start on `start_line` (`SpanMismatch`), or its text differs from `old_source`
(`OldSourceNotFound`). It does no I/O.

```rust
pub fn plan_edit_symbol(
    repo: &Path,
    request: &EditSymbolRequest,
    ting: &dyn TingClient,
) -> Result<PlannedWrite, EditSymbolRefusal>
```
Resolves the symbol through Ting (A1), reads its file, checks `base_hash` and then Ting's hash against the file, and
plans the splice in the file's own line endings, parse-checked. It writes nothing; `apply` writes. The rules are in
`crates/edits/SPEC.md`, section Planning an `edit`.

```rust
pub enum EditSymbolRefusal {
    Answer { outcome: Outcome, reason: String, candidates: Vec<Candidate> },
    Disk(files::FilesError),
}

pub struct Candidate {
    pub id: String,
    pub file: String,
    pub start_line: u32,
}
```
Why `plan_edit_symbol` wrote nothing. `Answer`: `outcome` is `Refused` (exit 1), `Stale` (exit 4) or `Unavailable`
(exit 3), `reason` is the one-sentence reason, and `candidates` lists the symbols a name matched when it matched more
than one (else it is empty). `Disk`: the file could not be read (exit 5). A `Candidate` is one matched symbol with where
it starts; it has no `Display`, and the cli renders it.
