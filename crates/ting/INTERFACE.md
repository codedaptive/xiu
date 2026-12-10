# ting interface

For the cli lane.

- `pub enum Part { A, B, C }` and `Part::commands()`: the spec's commands of each part.
  - A: `symbol`, `symbols-in`, `parse-check`, `changed`.
  - B: `references`, `reachable`, `orphaned-by`.
  - C: `module-path`, `imports`, `inline-check`.
- `pub fn is_available() -> bool`: true only when `ccting` is found on PATH (Windows: `ccting.exe`, then each PATHEXT extension) and `ccting --version` exits 0.
- `pub fn answers(part: Part) -> bool`: true only when `ccting` is found, `ccting --help` exits 0 and its Commands table lists every command of the part (`ccting <cmd> --help` exits 1, so it cannot be probed per command).
- The cli exits 3 "Code Chi Ting is not available" when `!answers(part)` for the part its command needs: `edit` and batch `edit` items need A; `rename` and `delete` need B; `move` and `inline` need C (`SPEC-xiu-surface`, "Needs Ting").

Part A, the typed calls. Each takes the repository folder and returns `Result<_, TingError>`.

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
- `pub enum TingError`: `NotAvailable`, `Failed { code: Option<i32>, stderr: String }`, `Unreadable { detail: String }`. It implements `Display` and `std::error::Error`.

What the answers promise:

- `Stale { hash }`: only the disk hash, no lines, bytes or source.
- `end_byte` is exclusive; lines are 1-based and inclusive.
- `parse_check` writes nothing and changes no index.
- `not_found` is an answer, not an error.
- The cli is to map `Failed` and `NotAvailable` to exit 3 (`SPEC-xiu-surface`).

Side effects: `is_available` and `answers` run `ccting` with input and errors discarded. The typed calls run `ccting <command> --path <repo> --json <operands>`, and `parse_check` writes the content to stdin. None writes a file. Dependencies: `serde` and `serde_json`, no other workspace crate.
