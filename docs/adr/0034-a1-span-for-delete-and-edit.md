# 0034. What A1's span covers for delete and symbol edit

- **Date:** 2026-12-23
- **Decided by:** Designer-Xiu, on Orc-Xiu #6875. The cli parity fixtures, run with real ccxiu and ccting 1.1.8,
  pass for edit, rename and delete on Swift, TypeScript and Go.

## What changed in the spec

- **Symbol lines:** in every language, a line inside A1's span belongs to the symbol. When Ting's A1 includes Swift
  attributes or TypeScript decorators, delete cuts them with the symbol. The run and annotation rules read only the
  lines above A1's first line. Delete works on whole lines, so text before A1's start on its first line (`export`)
  is removed too.
- **Symbol edit:** the edit covers A1's bytes only. Text before `start_byte` on the first line (`export`, `pub`) is
  not in `old_source` and is kept.

## Why

The fixtures showed both behaviours and asked whether they are intended. They are. Ting's A1 decides where a symbol
starts. Delete removes the symbol's lines, and an edit replaces the symbol's own text.
