# 0008: `read_current` is files' own read

- Date: 2026-12-11
- Decided by: Designer-Xiu, while Bob was away, on the files lane's pick (files #1972, after Orc-Xiu #1968). It is
  on Bob's review list, and he may change it.

## What changed in the spec
- **`SPEC-xiu-surface.md`, "Zone promises: files":**
  - Reads no longer promises `read_current(path)`; `read_current_at` is the only read files offers another zone.
  - Hash describes `hash_file`'s read itself rather than pointing at `read_current`.
- **"Zone promises: edits":** the two lines that said edits reads with `files::read_current` now name
  `read_current_at`.

This replaces ADR 0007's line that `read_current(path)` stays.

## Why
- **No other zone calls it.** cli (c3b66fb) and edits (fb6b90d) now read only through `read_current_at`, so on
  develop 8c36ede no caller of `read_current` is left outside files. A zone promise is what other zones may rely on,
  and nothing does.
- **Dead surface goes** (global rule 1). Keeping the promise would keep a public read on an absolute path, the very
  form ADR 0007 moved callers away from, open to the next caller. files keeps it inside the crate (`pub(crate)`),
  where `hash_file` and the batch record's reader use it.
