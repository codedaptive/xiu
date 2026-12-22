# 0024: refactor's symbol_text gives a symbol's lines as text

- Date: 2026-12-22
- Decided by: Designer-Xiu, for test clean-up (milestone xiu 2), on Coord-refactor's request #5430 (fix-forward
  rpwkmolz#2).

## What changed in the spec
`SPEC-xiu-surface.md`, "Zone promises: refactor":
- "Symbol cut" promises `symbol_text(text, range)`: the range's lines with their own line endings. A `start_line`
  of 0 reads as line 1, and an `end_line` past the end gives the lines that exist.
- `cut_symbol`'s `text` and inline's definition source are both `symbol_text` of their range.

## Why
- One function turns a symbol's range into its text, in refactor (house rule 1); cli's inline request stops
  slicing the text itself.
- `symbol_lines` never gives a `start_line` of 0, so reading 0 as 1 changes no answer and keeps the function total.
