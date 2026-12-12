# 0012: cli takes a file's language from its extension

- Date: 2026-12-12
- Decided by: Designer-Xiu, while Bob was away, on the cli lane's pick (cli #2115). It is on Bob's review list.

## What changed in the spec
- `SPEC-xiu-surface.md`, "Zone promises: cli", new section "A file's language".
- The Inline section's first line points to it.

## Why
- Inline and move need a language name. The refactor parts and Ting's C1 take one, but `SPEC-ting-xiu.md` gives none:
  A1 and C3 have no language field, and C1 is the only command that takes one.
- The extension is what Ting itself goes by, and Rust and Python each have a fixed few.
- The pick holds nothing up. Having Ting add a language to A1 would be Tessera's work, and it can replace the table
  later without changing what users see.
- The language is known only after A1 names the file, so the check comes after A1 and before C1, C2 or C3. A23's
  exit 3 holds.
