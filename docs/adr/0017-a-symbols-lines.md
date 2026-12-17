# 0017: A symbol's lines include its attributes, decorators and doc lines, and inline refuses a decorated definition

- Date: 2026-12-17
- Decided by: Designer-Xiu, while Bob was away, on refactor's question about decorated definitions in A21
  (refactor #2548, after Kong's sev 1 finding at `source_statement.rs:99`). It is on Bob's review list.

## What changed in the spec
`SPEC-xiu-surface.md`:
- "Zone promises: cli", "Rename and delete": a new bullet, "A symbol's lines". They are A1's lines with the run of
  `#[`, `@` and `///` lines directly above them. `delete`, `inline --delete` and `move` remove them. An attribute,
  decorator or doc line parted from the symbol, or written over several lines, is refused. In `--cascade apply`, the
  root's run is checked before the first write and each later member's when it is reached; a refusal there is a
  failure part-way, as stale and disk failures already are (Coord-cli #2598, their pick).
- "Zone promises: cli", "Move": the moved text is the symbol's lines, by that definition.
- "Zone promises: cli", the `inline` paragraph: the definition file is always read for the definition's lines.
- "Zone promises: refactor", "Inline":
  - the definition's source that cli passes is the text of the definition's lines, not A1's source alone;
  - a new bullet refuses a definition with a Python decorator or a Rust outer attribute;
  - `delete` removes the definition's lines.

## Why
- **A1 leaves the run out.** `ccting symbol adjacent_outer_lines` answers `start_line` 4 for a function with
  `#[test]` on line 3. Inline read only A1's source, so it could not see a decorator: a decorated `def` was inlined and
  lost its decorator. `delete` removed only A1's lines, so a deleted symbol's `#[cfg(test)]` or `@decorator` fell onto
  the next item, or broke the build at the end of a file.
- **Not a Ting fact.** Refactor's pick was for Ting's C3 to refuse a decorated definition. C3's reasons
  (`SPEC-ting-xiu.md`, C3) have none for it, and adding one changes Tessera's shipped contract. The run is in the
  definition's own file, and move already took it as part of the moved text. One definition now serves all three verbs.
- **Decorators and attributes are refused in inline (CHARTER, always-true 4).** Xiu cannot tell what a decorator or an
  attribute macro does to the body, so it cannot inline one safely. Doc lines change nothing and are not refused.
  Inert Rust attributes such as `#[inline]` and `#[must_use]` are refused too in this build, which keeps the rule
  short. Allowing them is on Bob's review list.
- **Runs over several lines, or parted by a blank line, are refused.** Where such a run starts cannot be read line by
  line, and a guess either leaves part of an attribute behind or takes a line that is not the symbol's.
- **One entry for inline.** `plan_inline(&InlineRequest)` keeps its name, with the definition's source as a field of
  the request. A second entry beside it would leave one with no caller, since every inline now needs the source
  (ADR 0016).
