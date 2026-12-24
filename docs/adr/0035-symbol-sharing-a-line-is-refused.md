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
did not ask to delete. Refusing that case keeps a delete from removing more than the symbol. The code does not refuse
it today; refactor owes the refusal.
