# 0020: refactor takes ting's types, cuts a symbol, and reads attribute lines one way

- Date: 2026-12-22
- Decided by: Designer-Xiu, for test clean-up wave 3 (milestone xiu 2, plan approved by Bob through creator #4746);
  the attribute line rule on Coord-refactor's question (#4954).

## What changed in the spec
`SPEC-xiu-surface.md`, "Zone promises: refactor":
- refactor depends on ting, for its data types only, and still never calls Ting. Its own copies of those types are
  gone, and `InlineVerdict::default()` is no longer promised: Rust does not let refactor implement `Default` for
  ting's type. `InlineRequest::default()` still gives the same empty refused verdict.
- A Rust attribute line is a line whose code is one or more whole outer attributes (`#[a] #[b]`). "Symbol lines"
  and the Rust import writer read it the same way.
- A new section, "Symbol cut", promises `cut_symbol`, `SymbolCut` and `CutSymbolRefusal`.

## Why
- One type per answer, in the lowest crate (house rule 1): cli's converters between ting's and refactor's copies go.
- One cut of a symbol's lines in refactor replaces three copies in cli (rule 1 and rule 4).
- Four readers of outer attributes disagreed on a line holding two of them; one reading now holds everywhere.
