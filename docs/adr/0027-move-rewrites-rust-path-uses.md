# 0027: move rewrites Rust path uses

- Date: 2026-12-23
- Decided by: Designer-Xiu, for Xiu 1.1.0 (milestone xiu 3, approved by Bob in #4746), on Orc-Xiu's request #5791
  item 1.

## What changed in the spec
`SPEC-xiu-surface.md`, "Move" under "Zone promises: cli":
- New "Path uses": a verified Rust place written with a path (`crate::old::name`, `old::name` through a module
  use) that names the source's module is rewritten to the target's module, spelled as the file spells it.
- The refusal of every path use is narrowed: Python `m.name` stays refused, and a Rust path to another module, a
  relative path, a qualified path or a path with a space or comment inside it is refused.

- Answers to refactor's questions (Orc-Xiu #6062): a file with only path uses gets no import edits; a first
  segment no top-level `use` binds (a `mod a` child) is relative and refused; path uses inside the moved text are
  rewritten as the target spells modules, so a moved recursive function names its new module.
- Later answers (refactor #6195, #6233; Orc-Xiu #6219, #6259, #6304): module segments of a rewritten path are
  not names the moved text uses; a crate C1 gave for a file in the move is `a path to another module`, a crate it
  did not give is `a path the writer does not read`; a place inside the moved text does not count for the hide
  refusal; a `use` line inside the moved text importing the symbol is rewritten, header lines skip imports inside
  the moved lines, and a relative `use` (Rust) or `from .` import (Python) there is refused, as is a group `use`
  of the symbol.

## Why
- 1.1.0 moves code that names an item by its path, not only by an import.
- Writing the full target path leaves module uses untouched, so a path rewrite never adds or edits an import.
- Python attribute uses need an import of the new module that the writer would have to add; that is left for a
  later release.
