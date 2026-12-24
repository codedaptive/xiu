# 0035. A symbol that shares its line with other code is refused by delete

- **Date:** 2026-12-23
- **Decided by:** Designer-Xiu, on Kong's two points on spec-a1-span (Orc-Xiu #6907, Kong #6904).

## What changed in the spec (Symbol lines)

- **Text before A1's start on its first line** goes with the symbol only when it holds words, `(`, `)` and spaces,
  which is the shape of modifiers (`export`, `pub(crate)`, `public static`, `async`). Anything else (`const x = 1;
  function b() {}`) is refused as `other code shares the symbol's line`.
- **Code after A1's end on its last line** that is not a comment is refused the same way.
- **Comment lines inside A1's span** are the symbol's. The rule that comment lines are never part of a symbol's lines
  covers only the lines above A1's first line.

## Why

`remove_symbol_lines` (`refactor/src/remove_symbol_lines.rs:21-32`) removes whole lines and checks only that the name
is there. A second statement sharing the symbol's first or last line would be deleted with it, losing code the user
did not ask to delete. Refusing that case keeps a delete from removing more than the symbol. When this ADR was written the code did not refuse it. Refactor and cli now do (cli-shared-line, cli #7088).

## Details (Coord-refactor #6928, same day)

- **Rust:** whole outer attributes, then modifiers, may stand before A1's start on its first line.
- **Whitespace:** tabs count as whitespace.
- **Trailing comments in other languages:** with no comment lexer, the trailing text is a comment only when it
  starts with `//`, `#`, or a `/*` that closes on the line with nothing after it. Refusing every trailing comment
  would disable a delete that works today (creator #6798).
- **Cascade:** cli reads each member's A1 by id before its cut. Ting's B3 gives lines only. No Ting change.

## Details (Coord-cli #6939, same day)

- Positions on a line are byte offsets in the raw file.
- The refusal names the first line that shares code.
- In a cascade, a member whose A1 is not found or ambiguous is refused (exit 1); a stale one is exit 4.

## Correction (Orc-Xiu #7089, same day)

A block comment that opens and closes in the leading text before A1's start counts as part of it, so
`#[a] /* c */ pub fn f` still deletes and moves as it did before the refusal. Dropping that case would have disabled a
working feature (creator #6798).

## Correction (Coord-refactor #7118, Kong 7113, same day)

After A1's end, in languages other than Rust, Python and the `#`-comment languages of the next correction
(`ruby`, `r`, `yaml`, `properties`), only `//` and a closed `/* */` count as a trailing comment. `#` does not, because in TypeScript it starts a private field (`m() {} #x = 1`), which delete would otherwise take.

## Correction (Orc-Xiu #7120, same day)

`#` also counts as a trailing comment in the languages Ting names whose line comment is `#`: `ruby`, `r`, `yaml` and
`properties`. That keeps `def f; end # note` deletable in Ruby. Everywhere else, the rule above stands.

## Interface (Orc-Xiu #7157, same day)

- `symbol_lines` and `cut_symbol` take `start_col` and `end_col`: line-relative bytes, the end exclusive. A column
  past its line's end means the line's end.
- The refusal is `SymbolLinesRefusal::OtherCode { line }`.
- `byte_column(content, line, byte)` is public. It turns a file byte offset into the line-relative column.
