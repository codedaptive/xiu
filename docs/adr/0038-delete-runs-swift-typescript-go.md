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
