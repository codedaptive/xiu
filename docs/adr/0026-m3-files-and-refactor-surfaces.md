# 0026: files' undo and recovery take their disk; refactor gives offsets and placed refusals

- Date: 2026-12-23
- Decided by: Designer-Xiu, for Xiu 1.1.0 (milestone xiu 3), on Orc-Xiu's notes #5807, #5827, #5881, #5914
  and request #5927.

## What changed in the spec
`SPEC-xiu-surface.md`, "Zone promises: files":
- Undo and recovery are `plan_undo_on`, `undo_batch_on`, `plan_recovery_on` and `recover_on`, on the supplied
  `&dyn Disk`. The `_within` forms of batch, undo and recovery (`plan_batch_within`, `apply_batch_with_stop`,
  `done_changes_within` and the undo and recovery `_within` forms) are no longer promised.
- `finished_batch_within` is no longer promised: nothing called it outside its own test.
- "Test disk": `MemoryDisk::fail_read` and `create_other`; reading an `Other` entry from `MemoryDisk` answers
  `InvalidInput`, as `RealDisk::append` does.

"The program": undo and recovery, with their dry-run plans, use the disk the program supplies (`host.disk`), not
`RealDisk` directly.

"Zone promises: refactor":
- `RemovedSymbol.offset` is the raw byte offset in `content` where the removed lines were.
- `SymbolLinesRefusal::placed(path)` and `CutSymbolRefusal::placed(path)` give `path:line: reason`, or
  `path: reason` when there is no line.

## Why
- Wave 4 gave logic its disk from the program (ADR 0025); undo and recovery were the last to move, and the old
  forms had no callers left.
- Dead code is removed (rule 1), so the spec stops promising it.
- One place formats a placed refusal, in refactor (house rule 1).
- The spec lines were written by the docs seat (0885fb22, 15222e9a, 5be5602e); this records why.
