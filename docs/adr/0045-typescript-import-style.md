# 0045. Refuse an ambiguous TypeScript import extension

- **Date:** 2026-12-29
- **Decided by:** Designer-Xiu, on Coord-refactor’s and Orc-Xiu’s recommendation (#9865, #9878).

## What changed

`SPEC-ting-xiu.md` C1 defines how Xiu chooses the extension of a relative import in TypeScript and TSX. If it
must infer a style and one importer mixes styles, Xiu names that file and refuses the move without writing.

## Why

`./a.js` and `./b.mjs` both use emitted extensions, but `./a.js` and `./b` give conflicting examples. Picking
the first or most common spelling would guess what the importer resolves. The choice is local to each file.
When the resolution mode requires an emitted extension or the import names a folder, no inference is needed.
