# 0007: files reads a path relative to the root

- Date: 2026-12-11
- Decided by: Designer-Xiu, while Bob was away, on the files lane's pick (files #1872) and Kong's review finding
  pkuw#1 (sev 1, `crates/files/src/lib.rs:21`). It is on Bob's review list, and he may change it.

## What changed in the spec
- **`SPEC-xiu-surface.md`, "Zone promises: files", Reads:**
  - a new read, `read_current_at(root, path)`, gives the bytes of the path under the root;
  - it refuses an empty or absolute path, one that names the root itself and one with a `..` part, before reading.
    That is line 103's set; files #1872 proposed it without "names the root", and the line keeps the two the same;
  - its errors name the path as the caller gave it;
  - it leaves the root and walls check to the caller.

  `read_current(path)` stays, as the same read on an absolute path.

## Why
- **Reasons name paths relative to the root** ("Paths as given", line 103). With only `read_current`, a caller passes
  an absolute path, and a read failure names that path. That puts the machine's own folders in an answer the spec
  says shows the path as the caller gave it. Reading through the root and the given path keeps the caller's path all
  the way to the reason.
- **Refusing the path before reading.** A read built from a path that is empty, absolute or has a `..` part could
  land outside the root before any check had run. So the read refuses those paths itself, as every call does on
  entry.
- **The root and walls check stays with the caller.** That check needs the walls and resolves links from the root
  down (line 104), and callers already make it before they read (`plan_edit_symbol_within`, cli's checks). Making the
  read repeat it would check every path twice.
- **A link whose target is gone reads `None`,** as `read_current` already does. What such a link means for a call
  (refused, or stale with a hash) is settled by the checks made before the read, not by the read itself.
