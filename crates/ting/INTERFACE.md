# ting interface

For the cli lane.

- `pub enum Part { A, B, C }` and `Part::commands()`: the spec's commands of each part.
  - A: `symbol`, `symbols-in`, `parse-check`, `changed`.
  - B: `references`, `reachable`, `orphaned-by`.
  - C: `module-path`, `imports`, `inline-check`.
- `pub fn is_available() -> bool`: true only when `ccting` is found on PATH (Windows: `ccting.exe`, then each PATHEXT extension) and `ccting --version` exits 0.
- `pub fn answers(part: Part) -> bool`: true only when `ccting` is found and `ccting <cmd> --help` exits 0 for every command of the part.
- The cli exits 3 "Code Chi Ting is not available" when `!answers(part)` for the part its command needs: `edit` and batch `edit` items need A; `rename` and `delete` need B; `move` and `inline` need C (`SPEC-xiu-surface`, "Needs Ting").
- Side effects: none besides running `ccting` with its output discarded. Dependencies: none.
