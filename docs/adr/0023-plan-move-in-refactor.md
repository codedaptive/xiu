# 0023: move's planning in refactor, and how move reads visibility

- Date: 2026-12-22
- Decided by: Designer-Xiu, for test clean-up wave 3 (milestone xiu 2), on Coord-refactor's notes #5191 and #5240;
  the visibility reading was Orc-Xiu's ruling #4959.

## What changed in the spec
- `SPEC-xiu-surface.md`, "Zone promises: refactor": a new section, "Plan a move", promises `plan_move` and its
  output, `MoveWrite`. The name differs from edits' `PlannedWrite`, which is another type.
- "Move" under "Zone promises: cli": a Rust symbol's visibility is read after its outer attributes with comments
  left out, so `#[a] /* c */ pub fn f()` is `pub`. A line whose block comment is still open at its end is read as
  it stands, as before.

## Why
- Move's planning is refactor behaviour (house rule 4); cli keeps the reads, hashes and the batch, the side effects
  at the edge.
- A comment between an attribute and `pub` does not change what the code means.
