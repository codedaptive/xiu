# 0040. Public line_count beside same_lines

- **Date:** 2026-12-24
- **Decided by:** Designer-Xiu, on Coord-refactor #7782 (refactor-ff-sev3-1224, uswynznuuptw#1).

## What changed in the spec (Delete, after `same_lines`)

`line_count(bytes)` is public. It gives the number of raw lines `same_lines` reads: each line ends at a newline, a
last line without one counts, and empty input gives 0. cli's `--cascade apply` uses it on each member.

## Why

cli's cascade needs the same line count that `same_lines` uses. One public function in refactor gives it, so cli does
not count lines a second, different way.
