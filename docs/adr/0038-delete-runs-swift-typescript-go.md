# 0038. Delete reads Swift, TypeScript and Go runs

- **Date:** 2026-12-23
- **Status:** built in tvuztvyqwywsxsrvvnsmnunnzkuqqxwk.
- **Decided by:** Designer-Xiu, for M3 language parity (Bob via creator #6798), on Orc-Xiu #7391. This needs nothing
  from Ting.

## What changed in the spec (Symbol lines)

- **Swift:** whole-line `@` attributes and `///` doc lines above a symbol are its run.
- **TypeScript and TSX:** whole-line decorators, and a `/** */` doc block ending directly above, are the run.
- **Go:** the `//` comment lines directly above, with no blank line between, are the run. This is Go's doc comment,
  directives included.
- **Skipped comment lines:** for these languages, plain `//` lines and closed `/* */` lines are skipped when finding
  the nearest code line above.
- **Parted runs:** a parted `@`, `///` or `/** */` is refused, as for Rust and Python.
- **Go groups:** a line whose only code is `)` ends a declaration group. It is no longer refused, so the function
  below an `import ( ... )` block can be deleted.
- **Other languages:** the annotation refusal now covers only the languages outside these six.

## Why

Before this, delete in these languages left doc comments and attributes behind or refused (the parity matrix's
"partial" delete cells). The rules mirror the Rust and Python ones. They need only the file's text.

## Details (Coord-refactor #7432, same day)

These are the seven points the run orders needed:
1. A Swift `////` line is a plain comment.
2. A Swift attribute on A1's first line goes with the symbol.
3. A TypeScript decorator may have a dotted name, and several may share a line.
4. `/**/` is a closed plain comment, not a doc block.
5. Literals are read per language. TypeScript regex literals and TSX text are not read.
6. A multi-line `/* */` ending on the nearest code line is refused as `BlockComment`.
7. A trailing `//` comment is left out when a line is read.

Swift and Go string forms were added beside TypeScript's.

## Possible string tails (Coord-refactor #7449, Kong sev 1, same day)

A Go `//` line can be the tail of a raw string, a TypeScript `//` line can be inside a template, and a Swift `///`
line can be inside a triple-quoted string. Taking such a line as the run would cut the closing quote and break the
file. A run or skipped comment line with an odd number of backticks (Go, TypeScript, TSX) or of `"""` (Swift) is
therefore refused as `Unreadable`. The line directly above a symbol is where such a string closes, so the rule
catches it there.
