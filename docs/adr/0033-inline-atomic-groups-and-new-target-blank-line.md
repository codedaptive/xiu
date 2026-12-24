# 0033. Inline treats bracketed groups as atomic; a new move target has a blank line only after header lines

- **Date:** 2026-12-23
- **Decided by:** Designer-Xiu, on Orc-Xiu #6847 (Coord-refactor #6846, refactor-parity-tests). The spec is matched
  to the code; no behaviour changes.

## What changed in the spec

- **Inline, Substitution:** "atomic" now also covers a group that opens with `(` or `[` and closes at the end of the
  argument. Such an argument is not wrapped again. This is the rule `refactor/src/inline/is_atomic.rs:29` has always
  followed.
- **Move, a target that does not exist:** the blank line before the moved text is written only when there are header
  lines. This is what `refactor/src/move_plan/target_changes.rs:19` does.

## Why

The parity tests found the spec narrower than the code in both places. The code's answers are correct: a bracketed
group needs no extra parentheses, and a file needs no leading blank line.
