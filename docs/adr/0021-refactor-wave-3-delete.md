# 0021: delete's line logic in refactor, and ting's type names

- Date: 2026-12-22
- Decided by: Designer-Xiu, for test clean-up wave 3 (milestone xiu 2), on Coord-refactor's notes #5093 and #5102.

## What changed in the spec
`SPEC-xiu-surface.md`, "Zone promises: refactor":
- "Delete" promises `shift_members` and `removed_line_change`, which moved from cli into refactor.
- The inline refusal reason is named as ting's type, `ting::RefusalReason`. refactor's alias `InlineRefusalReason`
  is not promised and goes once cli stops using it.
- With ting's `ImportLine`, an import line's number is a `u32`, as ting gives it, not a `usize`.

## Why
- Delete's line logic is refactor behaviour and lives beside `delete_cascade` (house rule 4).
- One name per type, the owner's (house rule 1); a temporary alias is no promise.
