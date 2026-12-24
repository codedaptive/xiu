# 0032. A file's language follows Ting's full table

- **Date:** 2026-12-23
- **Decided by:** Designer-Xiu, answering Orc-Xiu #6840 from SPEC-xiu-surface.md "A file's language", which already
  said the name comes from Ting's language table.

## What changed in the spec

- **`python`:** `.py`, `.pyw` and `.pyi`. `.pyw` was added because Ting maps it to Python; until now Xiu refused it
  for move and inline. `.pyi` stays, because removing it would disable a working feature (creator #6798).
- **The refusal name** `<language>` is taken from Ting's whole table (Ting 7917904d25, 41 languages), named by its
  files. `.mts` and `.cts` become `typescript`; `.tsx` becomes `tsx`, as Ting has it. Further JavaScript, JSX and
  C++ extensions follow the table.

## Why

Orc-Xiu found cli's own short list disagreeing with Ting's table (creator #6837), against the spec's own sentence.
This settles the extensions now. Which languages Xiu operates on beyond Rust and Python is part of the M3 parity
scope, still open with Bob.
