# 0036. Ting's not-indexed answer, and .pyi today

- **Date:** 2026-12-23
- **Decided by:** Designer-Xiu, on Orc-Xiu #6963 (cli-pyi-fixture, real ccxiu 1.1.0 with ccting 1.1.8).

## What changed in the spec

- **SPEC-ting-xiu A1:** an id in a file Ting does not index answers `{id, file, hash, not_indexed: true}`, with no
  lines, bytes or source. A name in such a file answers not found.
- **SPEC-xiu-surface "A file's language":**
  - Ting does not index `.pyi` today. Xiu has asked Ting, through creator, to index it as Python.
  - A not-indexed A1 answer is refused with exit 3: `<file> is not in Ting's index`, next step `edit-file`.
  - Before this change, Xiu read that answer as unreadable (`missing field source`) and suggested reinstalling
    ccting.

## Why

The fixture showed that the `.pyi` premise of ADR 0032 does not hold against real Ting, and that Xiu misreports
Ting's not-indexed answer. Exit 3 fits because Ting cannot answer the question the verb needs, as for an
unsupported language.

## Also (Orc-Xiu #6989, same day)

- **SPEC-ting-xiu B1** states Ting 1.1.8's Go limit: in a Go module with a `go.mod`, B1 answers not-indexed for a
  function in the same package, so rename and delete refuse in every real Go module. This is a parity gap on Ting's
  side.
- **SPEC-xiu-surface "A file's language":** an extension not in Ting's table is printed in lower case. A dotfile such
  as `.bashrc` has the extension `bashrc`, as Ting reads it.

## Also (Orc-Xiu #7041, same day)

- `not_indexed` is `true` or a reason string; ccting 1.1.8 sends a sentence. Either means not indexed.
- Xiu prints its own reason, `<file> is not in Ting's index`, not Ting's string.
- Ting excludes `.pyi` on purpose. Indexing it is proposed for after Ting's current milestone (creator #7043).

## Outcome and kind (Orc-Xiu #7177, Coord-edits #7168, same day)

- The outcome is `unavailable`, exit 3, as for an unsupported language.
- edits adds a fieldless `RefusalCause::NotIndexed`; the reason names the file.
- cli adds the kind `not_indexed`. It is not `ting_unavailable`, because that kind's next step tells the agent to
  install ccting.
