# 0010: How move is put together, name-only places, and Ting's stale answers

- Date: 2026-12-12
- Decided by: Designer-Xiu, while Bob was away, on the cli lane's seven move picks (cli #2073) and Coord-cli's
  name-only question (#2054). It is on Bob's review list, and he may change any of it.

## What changed in the spec
- **`SPEC-xiu-surface.md`, Commands:** `move` needs parts B and C. For a new target it also writes the parent module
  file or `__init__.py`.
- **"Zone promises: ting", Answers:** an answer that says Ting's index is behind one file is stale, exit 4, for A1, C1,
  C2 and C3 alike. C2's and C3's lines said exit 3. `NotCaughtUp` stays exit 3.
- **"Zone promises: cli", "Rename and delete":** new rule for name-only places.
- **"Zone promises: cli", new section "Move":** what Ting is asked, the moved text, header lines, importing files, new
  and existing targets, refusals in this build, and exit codes.

## Why
- **Move needs part B.** The charter ("What it does" 4) rewrites "every qualified reference and the imports". Only B1
  says which files refer to a symbol; C1 and C2 answer for one file at a time.
- **cli puts move together.** refactor already has the pure parts: `remove_symbol_lines`, `import_edits` and
  `plan_target_file`. Rename and delete work the same way: cli asks Ting and writes, and refactor plans.
- **Name-only places: rename goes ahead and delete refuses.** Real Ting marks a name-only place `complete: false` with
  the reason `NameOnly`. The spec already said unverified places are not an incomplete answer (A16). A rename leaves
  them as they are. A delete cannot: a name-only place may be a real use, and always-true 4 refuses a delete of a
  symbol something still reaches. ADR 0009 refuses `inline --delete` for the same reason.
- **Stale is exit 4.** `edit` already answers Ting's index being behind a file as stale (exit 4). The exit table keeps
  3 for Ting not answering, which `NotCaughtUp` is.
- **The refusals in this build**, cli's picks plus ones I added. Each prevents a move that the parse check passes but
  the build or a reader breaks on. Always-true 4 refuses what Xiu cannot do safely.
  - **A use written with a path is refused.** The charter wants it rewritten, but no part yet rewrites a path in place.
  - **A private Rust symbol used outside the target is refused.** cli's pick 5 kept the text and left the build to
    find it (A19). A19 is a test of Xiu, not a guard for a user's tree.
  - **A name the moved text uses from the source file's own top level is refused.** The target would need an import
    of a sibling item, and Python could then import in a circle.
  - **A target that already imports the symbol is refused**, as well as one that declares it. That import would then
    name the target's own item.
- **Attributes, decorators and `///` lines go with the symbol.** Leaving `#[derive]` or `@decorator` behind changes
  what the next item is. A `///` left with no item after it does not build.
- **Everything else** is the lane's pick as written: header lines from the source's imports, an existing target
  appended to after one blank line, the same file refused, sibling `__init__.py` read from disk, and the exit map.
