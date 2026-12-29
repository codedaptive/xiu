# 0047. Keep TypeScript move policies separate from project resolution

- **Date:** 2026-12-29
- **Decided by:** Designer-Xiu, on Orc-Xiu’s M3 request (#10006) and the inline clarification (#9971).

## What changed

`SPEC-xiu-surface.md` maps three independent TypeScript and TSX move settings to `TsOptions`. They default to
allowing the forms the planner supports. The live caller must supply a project config reader. The Inline section
also removes the exception for a verified async context that the current call-site answers cannot establish.

## Why

An alias, a re-export and a type-only binding can occur together. Disabling one should not block unrelated
bindings or require disabling the other two. The user chooses which forms Xiu may rewrite; the project’s
`tsconfig.json` determines how to spell the import. A reader that always reports no config would conceal the
project’s actual resolution mode.

For inline, C3 reports whether a call is verified and whether its arguments have side effects. Neither fact says
that the caller permits `await`. Xiu therefore cannot use a positive C3 verdict as proof of that context.
