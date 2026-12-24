# 0037. symbol_lines reads raw bytes and byte columns

- **Date:** 2026-12-23
- **Decided by:** Designer-Xiu, on Coord-refactor #7134 (Kong, sev 1, on refactor-leading-comment).

## What changed in the spec

- **The signature:** `symbol_lines(content, start_line, end_line, start_col, end_col, language)`.
- **The input:** `content` is the file's raw bytes. The columns are raw-byte offsets on their lines, as "Symbol lines"
  already says.
- **Decoding:** `symbol_lines` maps bytes to text through one refactor helper. `cut_symbol` calls it, and cli's
  inline passes its raw bytes.
- **Python:** the rule that a closed block comment before the modifiers counts as part of the leading text has no
  Python case, since Python has no block comment. `/* c */ def f` stays refused.

## Why

`symbol_lines` took lossily decoded text but raw-byte columns. Invalid UTF-8 earlier on a line would then shift A1,
and the shared-line check would judge the wrong text.

## As built (cli #7283, same day)

`symbol_lines` reads raw bytes and raw-byte columns, as decided above. The public `refactor::lossy_column(bytes, raw)`
maps a raw byte offset to its offset in the decoded text; cli's delete calls it. An earlier note here described
develop's older private helper by mistake.
