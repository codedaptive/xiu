# 0028: files' Refused says why

- Date: 2026-12-23
- Decided by: Designer-Xiu, for Xiu 1.1.0 (milestone xiu 3, approved by Bob in #4746), on Orc-Xiu's request #5791
  item 3 and note #5976.

## What changed in the spec
`SPEC-xiu-surface.md`, "Zone promises: files":
- "Errors": `FilesError::Refused` gains `why: RefusedWhy` (`OutsideRoot`, `OutsideWalls`, `Link`,
  `NotRegularFile`, `RecordPath`, `Record`, `OffUnix`, `Other`). `FilesError::refused(path, reason)` keeps its
  two arguments and gives `Other`; `refused_as(path, reason, why)` names one (Orc-Xiu #5999), so edits and cli
  callers keep building until they switch.
  `is_outside_root` reads `why`, not the reason text. Display is unchanged.
- "Test disk": `MemoryDisk::other_at_read(path)`; its fault is never cleared by `remove_file`, `rename` or
  `write_new` (qlkoltvr#1).

"Edits refusal kinds" under "Zone promises: cli": a files `Refused` still maps to `path_refused`; callers choose
by `why`, never by the text.

## Why
- Callers in edits and cli told refusals apart by matching reason text (Orc #3276: splitting needs a files kind).
  A typed field keeps the text free to change.
- One variant with a field, rather than eight variants, keeps every `match` on `FilesError` and the one Display
  as they are.
- No caller's answer changes: text, JSON and exit codes are as before.
