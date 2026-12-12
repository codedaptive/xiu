# 0011: What inline refuses because of place, shadowing and capture

- Date: 2026-12-12
- Decided by: Designer-Xiu, while Bob was away, on the refactor lane's six picks after squash pykvtutp (refactor
  #2086). It is on Bob's review list, and he may change any of it.

## What changed in the spec
`SPEC-xiu-surface.md`, "Zone promises: refactor", "Inline":
- a refusal's `InlineRefusalKind`;
- a number literal followed by `.` in the body is parenthesized;
- module names such as `__name__` are not built-in names;
- new rule "What changes with the place";
- new rule "Shadowing and capture".

## Why
- **Names whose meaning is the place they are written.** `line!`, `file!`, `module_path!` and the `include` macros
  give the place where they are written, so inlining changes their value. The panicking and asserting macros, `dbg!`
  and `Location::caller` report a location, and inlining moves it. Python's `locals`, `globals`, `vars`, `dir`, `eval`,
  `exec` and bare `super` read the scope they run in. All of these change meaning in the definition's own file too.
  Always-true 4 refuses a change Xiu cannot make safely. The lane picked the panic, assert and dbg macros; I added
  `todo!`, `unimplemented!` and `unreachable!`, which report a location the same way.
- **`await`.** Inlining an async function's body puts its `await` where the call's future was awaited, so the call
  awaits twice, or awaits outside an async context.
- **Shadowing.** ADR 0009 checked the body's names only away from the definition's file. In that file, a local at the
  call site with the same name as an item the body reads silently changes what the body reads. This was on the next
  review list (MOOT `1f558c86`); the lane found it in the code.
- **Capture, added.** The reverse case: an argument `i` substituted into a body that binds `i` itself (`[i * x for i in
  range(3)]` with `x` = `i`) reads the body's `i`. The parse check passes and the value is wrong.
- **Refuse when unsure.** refactor works on file text without a full scope analysis. A refusal costs one inline, while
  a wrong guess changes what the program computes.
- **The type and the literal rule** describe what the squash built. A literal before `.` (`1.real` in Python) does not
  parse, and `(1)` does.
