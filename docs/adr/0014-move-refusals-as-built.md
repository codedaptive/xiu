# 0014: Move's further refusals, as cli built them

- Date: 2026-12-12
- Decided by: Designer-Xiu, while Bob was away, confirming the cli lane's five picks in cli-move (cli #2146, zone/cli
  3bc3acb). It is on Bob's review list.

## What changed in the spec
`SPEC-xiu-surface.md`, "Zone promises: cli", "Move":
- the refusal text names the file;
- a target in another language is refused;
- a name-only place counts for the visibility refusal;
- a header line that binds part of what the target imports is refused;
- a top-level glob in the source is refused.

## Why
All five refuse a move that would leave code that does not build or does not mean the same, which always-true 4
asks for. None of them takes away a move the spec already promised.
- **Another language:** Rust text in a `.py` file is never right.
- **Name-only places:** a name-only place may be a real use, as ADR 0010 holds for delete.
- **A partial binding:** copying `use a::{x, y};` into a target holding `use a::x;` binds `x` twice, which Rust refuses
  to build.
- **A source glob:** a name the moved text uses may come from the glob, and a header line cannot be chosen for it.
- **The path in the refusal:** a move touches several files, so a refusal names the one it came from.
