# 0049. Separate Swift dependency evidence from the moved symbol's references

- **Date:** 2026-12-29
- **Decided by:** Designer-Xiu, on Coord-cli’s questions about Swift moves (#10174, #10215).

## What changed

`SPEC-xiu-surface.md`, Move, distinguishes the B1 answer used to find every place to edit from the B1 answers
used to resolve possible private dependencies. An incomplete candidate answer cannot establish a binding, with
the existing exception for verified places when `NameOnly` is the sole reason. Freshness checks still apply.

## Why

Candidate discovery can find declarations the moved code does not use. An incomplete list of references to
one of those declarations is not a reason to stop the move. But discarding a competing match at the very same
use could make an ambiguous binding look unique. If the planner cannot establish access for a required use,
the whole move must still refuse before writing.
