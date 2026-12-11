# ting interface

For the cli lane.

- `pub enum Part { A, B, C }` and `Part::commands()`: the spec's commands of each part.
  - A: `symbol`, `symbols-in`, `parse-check`, `changed`.
  - B: `references`, `reachable`, `orphaned-by`.
  - C: `module-path`, `imports`, `inline-check`.
- `pub fn is_available() -> bool`: true only when `ccting` is found on PATH (Windows: `ccting.exe`, then each PATHEXT extension) and `ccting --version` exits 0.
- `pub fn answers(part: Part) -> bool`: true only when `ccting` is found, `ccting --help` exits 0 and its Commands table lists every command of the part (`ccting <cmd> --help` exits 1, so it cannot be probed per command).
- The cli exits 3 "Code Chi Ting is not available" when `!answers(part)` for the part its command needs: `edit` and batch `edit` items need A; `rename` and `delete` need B; `move` and `inline` need C (`SPEC-xiu-surface`, "Needs Ting").

Parts A, B and C, the typed calls. Each takes the repository folder and returns `Result<_, TingError>`. `repo` must be an existing folder, else `NotAvailable`; a relative `repo` is relative to the caller's working directory.

- `pub fn symbol(repo: &Path, id_or_name: &str) -> Result<SymbolAnswer, TingError>` (A1).
  - `SymbolAnswer`: `Found(FoundSymbol)`, `Ambiguous(Vec<SymbolPlace>)`, `Stale { hash }`, `NotFound { message }`.
  - `FoundSymbol`: `place: SymbolPlace` and `source`.
  - `SymbolPlace`: `id`, `name`, `kind`, `file`, `start_line`, `end_line`, `start_byte`, `end_byte`, `hash`.
- `pub fn symbols_in(repo: &Path, file: &str) -> Result<SymbolsInAnswer, TingError>` (A2).
  - `SymbolsInAnswer`: `Found(FileSymbols)`, `Stale { hash }`, `NotFound { message }`.
  - `FileSymbols`: `file`, `hash`, `symbols: Vec<FileSymbol>`.
  - `FileSymbol`: `id`, `name`, `kind`, `start_line`, `end_line`, `start_byte`, `end_byte`.
- `pub fn parse_check(repo: &Path, path: &str, content: &[u8]) -> Result<ParseCheckAnswer, TingError>` (A3).
  - `ParseCheckAnswer`: `Parses`, `Errors(Vec<SyntaxError>)`, `Unsupported { reason }`.
  - `SyntaxError`: `line`, `col`, `message`.
- `pub fn changed(repo: &Path, paths: &[&str]) -> Result<ChangedAnswer, TingError>` (A4).
  - `ChangedAnswer`: `accepted: Vec<String>` and `refused: Vec<RefusedPath>`.
  - `RefusedPath`: `path` and `reason`.
- `pub enum TingError`. It implements `Display` and `std::error::Error`.
  - `NotAvailable`: no `ccting` on PATH, or it cannot start, or `repo` is not an existing folder.
  - `Failed { code: Option<i32>, stderr: String }`: `ccting` exited non-zero (a usage error, or no index at or above the folder). `code` is `None` only when a signal killed it.
  - `Unreadable { detail: String }`: stdout was not the expected JSON, or the output could not be collected.
  - `OutsideRepo { index: String }`: `ccting` answered from the index at `index`, not from `repo`'s own.

Part B, the typed calls (B1 to B3).

- `pub fn references(repo: &Path, id_or_name: &str) -> Result<Lookup<ReferencesAnswer>, TingError>` (B1).
- `pub fn reachable(repo: &Path, id_or_name: &str) -> Result<Lookup<ReachableAnswer>, TingError>` (B2).
- `pub fn orphaned_by(repo: &Path, ids: &[&str]) -> Result<Lookup<OrphanedByAnswer>, TingError>` (B3).
- `Lookup<T>`: `Answered(T)`, `Ambiguous(Vec<SymbolPlace>)`, `NotFound { message }`, `NotCaughtUp { message, completeness }`.
  - `Ambiguous` keeps every candidate in Ting's order. Ids may repeat, so each keeps its `start_line`.
  - `NotCaughtUp`: Ting's index is not caught up, so it gave guidance in place of an answer. A caller refuses it with exit 3 (Ting did not answer the question; `SPEC-xiu-surface` exit 3).
  - With several ids, `orphaned_by` takes the first that matches none or several as the whole answer (`NotFound` or `Ambiguous`). A `NotFound` message quotes the id that failed; an `Ambiguous` answer does not name it, so ask each id on its own to find which.
- `ReferencesAnswer`: `id`, `places: Vec<ReferencePlace>`, `files: Vec<FileHash>`, `completeness`.
  - `ReferencePlace`: `file`, `line`, `col`, `end_col`, `kind: PlaceKind`, `verified`. `PlaceKind`: `Definition`, `Use`, `Import`, `TestName`.
- `ReachableAnswer`: `id`, `reached`, `by: Vec<ReachedBy>`, `from_outside`, `files`, `completeness`.
  - `ReachedBy`: `id: Option<String>` (none for a use at file level), `file`, `line`, `kind: ReachKind`. `ReachKind`: `Call`, `Reference`, `Test`.
- `OrphanedByAnswer`: `ids`, `orphaned: Vec<Orphan>`, `files`, `completeness`.
  - `Orphan`: `id`, `name`, `kind`, `file`, `start_line`, `end_line`.
- `FileHash`: `file`, `hash: Option<String>` and `stale`. `hash` is the SHA-256 (lowercase hex) of the file on disk, and `None` when the file is deleted. `stale` is per file: Ting's index for it is behind the disk.
- `Completeness`: `complete` and `reasons: Vec<CompletenessReason>`, as Ting gives them. What to do with an incomplete answer is the caller's decision.
  - `CompletenessReason`: `kind: ReasonKind` and `detail`. `ReasonKind`: `NotIndexed`, `Unresolved`, `NameOnly`, `Dynamic`, `Stale`, and `Other(String)` for any kind not named, with Ting's text as given.

Part C, the typed calls (C1 to C3). `Lookup<T>` is part B's.

- `pub fn module_path(repo: &Path, file: &str, language: &str) -> Result<ModulePathAnswer, TingError>` (C1). `language` is `rust` or `python`.
  - `ModulePathAnswer`: `Found(FileModulePath)`, `NotFound { file, hash, language, message }`, `Unsupported { reason }`.
  - `FileModulePath`: `file`, `hash`, `language`, `module_path`, `crate_name`, `parent` and `files`; all but `file` and `language` are `Option`. `files` is `None` until Ting sends it.
  - `NotFound`: Ting gives the file no module path. `hash` is `None` when the file is not on disk.
  - `Unsupported`: a language other than Rust or Python.
- `pub fn imports(repo: &Path, file: &str) -> Result<ImportsAnswer, TingError>` (C2).
  - `ImportsAnswer`: `Found(FileImports)`, `Stale { file, hash }`, `NotFound { file, hash, message }`, `Unsupported { reason }`.
  - `FileImports`: `file`, `hash: Option<String>`, `imports: Vec<ImportLine>`, `not_indexed: Option<String>` and `files: Option<Vec<FileHash>>` (`None` until Ting sends it). It has no `stale` field.
  - `ImportLine`: `line` (1-based), `text`, `names: Vec<String>` and `from: Option<String>`.
  - `Stale`: Ting's index of the file is behind the disk, past its time bound. Only `file` and `hash` come back. A caller refuses it with exit 3.
  - `NotFound { file, hash, message }`: Ting gives no imports for the file (outside the repo, or no readable regular file); `hash` is `None` when Ting sends none; a caller refuses the whole call, exit 1, with Ting's message as the reason.
- `pub fn inline_check(repo: &Path, id_or_name: &str) -> Result<InlineCheckLookup, TingError>` (C3). Ids are opaque.
  - `InlineCheckLookup`: `Checked(Lookup<InlineCheckAnswer>)`, `Stale { hash }`, `Unsupported { id: Option<String>, reason }`.
  - `Stale`: as for `imports`; only the disk `hash` comes back, and a caller refuses it with exit 3.
  - `Unsupported`: `id` is `None` for a language other than Rust or Python, and `Some` for a symbol that is not a function or method, such as a struct or class.
  - `InlineCheckAnswer`: `id`, `verdict: InlineVerdict`, `call_sites: Vec<CallSite>`, `files: Vec<FileHash>` and `completeness: Option<Completeness>`.
  - `InlineVerdict`: `Inlinable { body, params: Vec<InlineParam> }` or `Refused { reason: RefusalReason }`. `InlineParam`: `name: Option<String>` (`None` for a Rust pattern) and `text`.
  - `RefusalReason`: `Defer`, `Spawn`, `Captures`, `MultiReturn`, `SideEffectArg`, `NotSingleStatement`, and `Other(String)` for any kind not named.
  - `CallSite`: `file`, `line`, `col`, `end_col` (the called name's span), `verified`, `side_effects` and `kind: Option<PlaceKind>` (`None` until Ting sends it).

What the answers promise:

- `Stale { hash }`: only the disk hash, no lines, bytes or source.
- `end_byte` is exclusive; lines are 1-based and inclusive.
- `parse_check` writes nothing and changes no index.
- `not_found` is an answer, not an error.
- The cli maps `Failed`, `NotAvailable` and `Unreadable` to exit 3 and `OutsideRepo` to exit 1 (refused).
- `ccting` answers from the nearest index at or above `--path`, so every typed call except `parse_check` (its answer has no `indexState`) refuses an answer whose top-level `indexState` names no folder equal to the canonical `repo`. On Windows both are compared in plain form: the `\\?\` verbatim prefix (`\\?\UNC\` included) is dropped and the drive letter's case is ignored.
- `references` leaves out the places of a stale file; `reachable` and `orphaned_by` keep the entries of a stale file.
- `not_found` and `NotCaughtUp` are answers, not errors.
- `SyntaxError`: `line` is 1-based and `col` 0-based, in UTF-16 units.

Side effects: `is_available` and `answers` run `ccting` with input and errors discarded. The typed calls run `ccting <command> --path <repo> --json <operands>` with no working directory set, and `parse_check` writes the content to stdin. None writes a file. Dependencies: `serde` and `serde_json`, no other workspace crate.
