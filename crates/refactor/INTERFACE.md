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

Line convention: line numbers are 1-based and inclusive.

Every item is pure: no I/O and no dependencies. Nothing calls Ting yet: the caller passes Ting's answers as data, and the wiring comes later.
