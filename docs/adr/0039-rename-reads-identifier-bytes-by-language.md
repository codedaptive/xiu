# 0039. Rename reads identifier bytes by language

- **Date:** 2026-12-24
- **Decided by:** Designer-Xiu, on Orc-Xiu #7574 (Coord-refactor #7572, Kong sev 1).

## What changed in the spec (Rename)

`rewrite_file` and `rewrite_plan` take each file's language. Their whole-identifier and whole-word checks use the
identifier bytes rule of "Symbol lines", so `$` is a name byte in TypeScript, TSX, JavaScript and JSX.

## Why

Without the language, rename treated `$` as a separator. A TypeScript rename of `x` could then touch `$x`, or refuse
a place at `$x`. This is the same rule delete already follows.
