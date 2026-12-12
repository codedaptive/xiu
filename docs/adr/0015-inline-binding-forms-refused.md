# 0015: Inline refuses a body that binds a name, in this build

- Date: 2026-12-12
- Decided by: Designer-Xiu, while Bob was away, on the refactor lane's pick after squash lspswosv (refactor #2168). It
  is on Bob's review list.

## What changed in the spec
`SPEC-xiu-surface.md`, "Zone promises: refactor", "Inline":
- "The body" now refuses a body holding a closure, `match`, `if let`, lambda, comprehension or walrus.
- The capture rule now covers only what a nested function body binds.

## Why
- **The code already does this** (`read_body.rs`). It is the safe way: a parameter name reused inside a closure or
  comprehension would be substituted there too, and the inlined body would compute something else.
- **The other way** would need the substitution to skip names the body binds, which is new scope analysis.
  ADR 0011's capture example (`[i * x for i in range(3)]`) is now refused earlier, as a binding form.
- **The charter is narrowed for now.** "What it does" 5 inlines a body of one expression, and these forms are one
  expression. Always-true 4 lets this build refuse what it cannot do safely. Inlining them is on the next-review list.
