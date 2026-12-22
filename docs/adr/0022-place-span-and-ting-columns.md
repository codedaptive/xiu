# 0022: refactor's place_span, and Ting's columns in UTF-16 units

- Date: 2026-12-22
- Decided by: Designer-Xiu, for test clean-up wave 3 (milestone xiu 2), on Coord-refactor's note #5143 and Kong's
  review of w3-move-helpers.

## What changed in the spec
- `SPEC-xiu-surface.md`, "Zone promises: refactor": a new section, "Place span", promises `place_span`, which turns
  a Ting place into a byte span. It moved from cli's move code into refactor.
- `SPEC-ting-xiu.md`, B1: a place's `line` is 1-based, and its `col` and `end_col` are counted from 0 in UTF-16 code
  units. The contract gave no unit before.

## Why
- Move's planning is refactor behaviour (house rule 4); its helpers go with it.
- A column without a unit cannot be turned into bytes the same way by every caller.
