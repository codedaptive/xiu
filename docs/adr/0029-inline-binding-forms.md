# 0029: inline takes bodies with binding forms

- Date: 2026-12-23
- Decided by: Designer-Xiu, for Xiu 1.1.0 (milestone xiu 3, approved by Bob in #4746), on Orc-Xiu's request #5791
  item 2. It replaces ADR 0015's refusal.

## What changed in the spec
`SPEC-xiu-surface.md`, "Inline" under "Zone promises: refactor":
- "The body": closures, `match` and `if let` (Rust) and lambdas, comprehensions and walrus (Python) are no longer
  refused. `while let`, `let ... else` and Python's `match` statement stay refused (not one expression).
- New "Binding forms in the body": the scope of each form's names, and which Rust pattern identifiers bind; an
  identifier refactor cannot classify refuses the body.
- "Substitution": a parameter is not replaced inside a form that binds the same name.
- "Shadowing and capture": an argument substituted inside a form that binds a name it uses is refused; a walrus
  target is refused when it is a parameter or the calling file names it elsewhere; names a form binds are not read
  from outside.

## Why
- 1.1.0 inlines the everyday one-expression bodies these forms make (CHARTER, "What it does" 5).
- Scopes follow each language's rules; where refactor cannot tell what a name means it refuses, as before.
- A walrus leaks into the caller's scope, so it is judged against the whole calling file, the conservative choice
  the shadowing check already makes.
