# refactor interface

For the cli lane.

Rename (all in `refactor`):
- `pub struct Place { start_byte: usize, end_byte: usize, kind: PlaceKind, verified: bool }`: one place as the byte span `[start_byte, end_byte)` into a file's exact bytes. The caller maps Ting's B1 file/line/col answer onto it.
- `pub enum PlaceKind { Definition, Use, Import, TestName }`: the kind of a B1 place. `TestName` is a test function's name that carries the symbol's name as a word.
- `pub struct FilePlaces { path: String, content: Vec<u8>, places: Vec<Place> }`: one file's input to a plan.
- `pub struct FileRewrite { content: Vec<u8>, lines_changed: Vec<usize>, unverified: Vec<Place> }`: the new content (every byte outside the changed spans kept, line endings included); the 1-based lines of the input that changed, ascending and unique; the unverified places left untouched, ascending by `start_byte`.
- `pub struct Refusal { place: Place, line: usize, reason: String }`: the place refused, the 1-based line of its start, and why.
- `pub struct PlanRefusal { path: String, refusal: Refusal }`: the first file's refusal, with its path.
- `pub fn rewrite_file(content: &[u8], old_name: &str, new_name: &str, places: &[Place]) -> Result<FileRewrite, Refusal>`: renames `old_name` to `new_name` at every verified place and at every `TestName` place, verified or not. Unverified places of any other kind are left untouched and returned in `unverified`. Refuses, changing nothing, the first place that is empty, outside the file or overlapping another; a verified definition, use or import whose text is not `old_name` as a whole identifier; and a test name without `old_name` as a whole word. Exact duplicate places count once. Two places on the same span that differ in kind or verified overlap and are refused, the reason naming the span and both places' kind and verified. Spans that only touch do not overlap.
- `pub fn rewrite_plan(files: &[FilePlaces], old_name: &str, new_name: &str) -> Result<Vec<FileRewrite>, PlanRefusal>`: all or nothing. One `FileRewrite` per file, in input order, or the first file's refusal with its path and no rewrite.

Delete (all in `refactor`):
- `pub struct Reachability { reached: bool, by: Vec<Caller>, from_outside: bool }` (`Default`): Ting's B2 answer for one symbol.
- `pub struct Caller { id: String, file: String, line: u32, kind: CallerKind }`: one entry of `by`.
- `pub enum CallerKind { Call, Reference, Test }`: how a caller reaches the symbol.
- `pub enum Decision { Allowed, Refused(String) }`: the sentence names the cause.
- `pub fn decide_delete(answer: &Reachability, allow_test_callers: bool) -> Decision`: refuses when `from_outside`; when `reached` is true with no caller listed; when `reached` is false with a caller listed; and when any caller is not a `Test` (it names the first such caller as `<id> at <file>:<line>`). When only `Test` callers remain, it refuses unless `allow_test_callers`. Not reached and no callers: `Allowed`.
- `pub trait ReachAnswers { fn orphaned_by(&self, set: &[String]) -> Vec<String>; fn reachable(&self, id: &str) -> Reachability; }`: implemented by the caller. `orphaned_by` is B3, `reachable` is B2.
- `pub enum CascadeMode { Off, Preview, Apply }`: `Off` deletes the root only; `Preview` reports the B3 chain and removes nothing; `Apply` removes the chain one member at a time.
- `pub enum CascadeOutcome { Refused { reason }, Previewed { chain }, Removed { removed }, Stopped { removed, at, reason } }`: `Refused`, the root failed `decide_delete`, nothing removed. `Previewed`, the chain in discovery order, root first; it may include a member that `Apply` would stop at. `Removed`, the ids removed in order (`Off`, or an `Apply` that removed the whole chain). `Stopped`, `Apply` stopped at member `at` that B2 still reports reached; `removed` stay removed and `at` was not removed. `Stopped` is a reported outcome, not a refusal; the exit code is the cli's to map.
- `pub fn delete_cascade<E>(root: &str, mode: CascadeMode, allow_test_callers: bool, answers: &impl ReachAnswers, remove: impl FnMut(&str) -> Result<(), E>) -> Result<CascadeOutcome, E>`: the root must pass `decide_delete` on its B2 answer first, in every mode. The chain starts with the root; B3 is asked again with the chain so far until a round adds no new id. `Apply` asks B2 again for each member after the root and stops at the first one `decide_delete` refuses. `remove` is called once per symbol removed. A `remove` error is returned at once; members already removed stay removed.

Removal (all in `refactor`):
- `pub struct RemovedSymbol { content: Vec<u8>, start_line: usize, end_line: usize }`: the content with the lines gone (every other byte as it was) and the removed range.
- `pub enum RemoveRefusal { EmptyRange { start_line, end_line }, OutsideFile { start_line, end_line, line_count }, NameNotInRange { name, start_line, end_line } }`: implements `Display`, one sentence each. `OutsideFile` is a range that starts at line 0 or ends past the last line.
- `pub fn remove_symbol_lines(content: &[u8], start_line: usize, end_line: usize, name: &str) -> Result<RemovedSymbol, RemoveRefusal>`: removes lines `start_line..=end_line`, each with its own line ending (LF or CRLF), and keeps every other byte. A last line with no final newline is a line. Refuses, changing nothing, on `end_line < start_line`, on a range outside the file, and when `name` is not a whole identifier somewhere in the range. A byte of 0x80 or more counts as part of an identifier.

Walls (all in `refactor`):
- `pub enum WallsVerdict { Allowed, Refused { path: String, reason: String } }`.
- `pub fn check_walls<S: AsRef<str>>(walls: Option<&str>, paths: &[S]) -> WallsVerdict` takes the value of `CODETEAM_ZONE_WALLS` (the caller reads the environment) and the repo-relative paths a call will write; returns `Allowed`, or `Refused` for the first path outside with `reason` = `outside the zone walls: <path>`; the caller exits 1. No value, an empty value, or only empty colon segments: everything is allowed. `/` is a separator on every OS; `\` only on Windows, elsewhere part of a name. Matching is by whole path components. A path that climbs out with `..` or is absolute (`/x`, `C:\x`, `\\server`) is outside on every OS. A wall of `.` covers the whole repo; a drive wall such as `C:\x` stays one wall and covers nothing.

Import writers (all in `refactor`):
- `pub fn rust_import_edits(item: &str, old_module: &ModulePath, new_module: &ModulePath, crates: &ModuleCrates, imports: &[ImportLine], file_lines: &[&str]) -> Result<Vec<ImportEdit>, ImportRefusal>`: the line edits that make a Rust file import `item` from `new_module` and stop importing it from `old_module`. `crates` gives C1's crate of the old module's file, of the new module's file and of the importing file. The old and new modules are compared and written as the file spells them: in a file of another crate, C1's `crate::rest` is `<lib>::rest`, `<lib>` being C1's crate of the module, as given. A file with no crate counts as another crate. A module with no crate is used as C1 gives it. `imports` is Ting's C2 answer, never a stale one: a stale answer (Ting's `stale: true`) is never given to a writer, and the caller answers it as stale (exit 4); `file_lines` is every line of the file in order (a trailing `\r` is ignored). C2 supplies `line`, `names` and `from`; each import's own lines are read from `file_lines` at `line`, so indentation and trailing comments come from the file.
  - Refused before anything is read: an import whose lines are outside the file or do not start with Ting's text (`an import that does not match the file`), and a use with an attribute on its own line (`an attributed use`). This applies to every import in `imports`.
  - Forms read: `use a::b::x;`, the same with an `as` alias (kept), and a one-line `use a::b::{x, y};`, each with an optional trailing comment (kept when the use is rewritten in place).
  - An import touches the item when its C2 `names` or its code (the text before any `//` comment, as a whole word) name the item or a name an old entry binds it to, or it is a glob from `old_module` at any brace depth (the module part of an import is compared with the spelled module, so `my_lib::old::*` in another crate is a glob of `crate::old`). Every touching import must be a form above. Top-level is judged by the file line's indentation: an indented import that touches the item is refused (`a use inside a block`).
  - A sole old use is replaced where it stands by `use <new_module>::<entry>;` (`<new_module>` as the file spells it, above). When the name is already bound by a use of `new_module`, it is deleted instead. An entry in a group leaves the group (without braces when one name is left), and `use <new_module>::<entry>;` is inserted unless the name is already bound.
  - "Already imported" counts only a use of `new_module` that binds the same name, alias included. With no use from `old_module`, `use <new_module>::<item>;` is added unless that holds.
  - A new line goes after the last unindented import. With none, after the leading inner block: the last line of the last `//!` line, `/*! */` block or `#![...]` attribute, reached over blank lines, `//` and `/* */` comments (nested ones too), and over what follows a closing `*/` on its line; with none of those, before line 1. An indented import is never the insertion point.
  - Attributes: a deleted use takes the outer attribute lines directly above it with it; a use replaced in place keeps them.
  - Refused, naming the line and form, with nothing edited:
    - a glob, `self` in a group, nested braces, a leading `::`, a relative path, a use over several lines, a use inside a block, a re-export, two statements on one line, any other form not read;
    - where the writer reads the lines above a use (a deleted use, a group whose name moves, a use of the new module): an attribute over several lines, an attribute separated from its use by a gap, and a multi-line block comment above the use;
    - an attributed group whose name moves (`an attributed use group`), and an attributed use of the new module (`an attributed use of the new module`);
    - a touching import, from any module, that binds the name the item is bound by to a different item (`a different item of the same name`).
- `pub fn python_import_edits(item, old_module, new_module, imports, file_lines) -> Result<Vec<ImportEdit>, ImportRefusal>`: the same signature and reading of `imports` and `file_lines`; the same for `from <module> import <item>`.
  - Forms read: `from m import a, b`, aliases, and parenthesized imports over one or several lines. A one-line import keeps its trailing comment when rewritten in place.
  - Plain `import m` lines are never edited, but count as imports when a line is placed and when a name clash is judged.
  - Each import from `old_module` keeps its own binding (its alias, else the item's name). A sole name is replaced where it stands by `from <new_module> import <item>` with its alias, or deleted when that name is already bound. When the item shares the import with other names, it loses the item, and the new line is added after the last unindented import.
  - "Already imported" counts only an unindented `from <new_module>` import of the item that binds the same name, alias included, or an earlier import from `old_module`. With no import from `old_module`, the line is added unless that holds.
  - A new line goes after the last unindented import (plain ones included). With none, after the shebang, the coding line, leading `#` comments and the module docstring. An indented import is never the insertion point, and an indented import that touches the item is refused (`an import inside a block`).
  - Refused, with nothing edited:
    - the refusals before anything is read, as above (`an attributed use` is judged by the same `#[` start-of-line test);
    - a glob from `old_module`, a relative import, a `__future__` import, an import inside a block, a backslash continuation, an import form not read, a moved name that shares its line inside a multi-line parenthesized import;
    - any import binding the name the item is bound by with something else, plain `import x` and `import x as y` included (`a different item of the same name`);
    - a move to or from `__future__`, as `ImportRefusal::UnsafeMove`.
- `pub fn import_edits(language: &str, item, old_module, new_module, crates: &ModuleCrates, imports, file_lines) -> Result<Vec<ImportEdit>, ImportRefusal>`: dispatches `rust` and `python`. Any other language is refused with `ImportRefusal::UnsupportedLanguage`, displayed `not supported for <language> yet`. `crates` is read by the Rust writer only.
- `pub enum ImportEdit { InsertAfter { line, text }, Replace { line, text }, Delete { line } }`:
  - lines are 1-based and refer to the original content; `InsertAfter` with line 0 goes before the first line; `text` carries no line ending;
  - the writers return edits in ascending line order, a `Replace` or `Delete` on a line before an `InsertAfter` on it; the applier applies them bottom-up.
- `pub struct ImportLine { line: usize, text: String, names: Vec<String>, from: Option<String> }`: C2's answer for one import: the 1-based first line, its text from `pub`, `use`, `from` or `import` to its end with its lines joined by `\n` and no indentation, trailing comment or attribute, the names it brings in, and `from`: `None` for an import with no `from` clause (a Python plain import: `import a.b`, `import a, b`), otherwise the module path as Ting gives it.
- `pub struct ModulePath(pub String)`: C1's path as Ting gives it; in Rust it names the module's crate as `crate`, and the Rust writer spells it for a file of another crate.
- `pub struct ModuleCrates { old_module: Option<String>, new_module: Option<String>, file: Option<String> }` (Default): C1's crate of the old module's file, of the new module's file and of the importing file; None where C1 gives none (a Python file, a file outside a library's module tree). The Python writer does not read it.
- `pub enum ImportRefusal { UnsupportedLanguage { language }, UnsafeForm { line, form }, UnsafeMove { form } }`: implements `Display`. `UnsafeForm` shows `line N: <form> cannot be rewritten safely; nothing was changed`. `UnsafeMove` refuses the move itself, with no line: `<form> cannot be rewritten safely; nothing was changed`; today it is a move to or from `__future__`.

### Creating a move's target file
`plan_target_file(language, &TargetFacts) -> Result<TargetFile, TargetRefusal>` answers what a move needs to create a
target file that does not exist, as data. It writes nothing; the caller applies it all in one batch.
- **Facts:** `TargetFacts` gives the new file's module path, its parent (the file declaring its parent module) and its
  crate. It also gives the `use` or import lines the new file needs, every line of the parent file, and where the
  rewritten references are, as `ReferenceSite`s (file and crate). For Python it adds whether the target folder has
  `__init__.py` and whether its sibling folders do.
- **Rust:** `TargetFile::Rust { lines, parent_edit }`. `lines` are the new file's `use` lines and nothing else (no `//!`
  doc). `parent_edit` is one `ImportEdit::InsertAfter` adding `mod <name>;` to the parent:
  - after the parent's last top-level `mod <name>;` declaration, so that declaration's attribute lines stay with it;
    inline `mod x { }` blocks don't count;
  - with no such declaration, after the leading inner block, as above;
  - with the least visibility the references need: private when all are in the parent file, `pub(crate)` when any is
    elsewhere in the crate, `pub` when another crate refers.
- **Python:** `TargetFile::Python { lines, init_file }`. `lines` are the import lines. `init_file` is true only when the
  target folder lacks `__init__.py` and its siblings have one; the file is created empty.
- **Refusals:** `TargetRefusal`, one plain sentence, nothing changed: `ModClash { line, name }` ("line N: the parent
  module already declares mod <name>; nothing was changed"); `CrateRoot`, when the parent is null ("the target is a
  crate root, which has no parent module to declare it in; nothing was changed"); `UnsupportedLanguage { language }`
  ("not supported for <language> yet").

Line convention: line numbers are 1-based and inclusive.

Every item is pure: no I/O and no dependencies. Nothing calls Ting yet: the caller passes Ting's answers as data, and the wiring comes later.
