# 0004: How paths are judged, and which failure a batch reports

- Date: 2026-12-11
- Decided by: Designer-Xiu, while Bob is away, answering the files and cli lanes, Orc-Xiu, Kong and Nagatha (#1141,
  #1151, #1157, #1288, #1291, #1370, #1372, #1378, #1394, #1423, #1493, and the answer to files #1500). Each one filled
  a gap that ADR 0003's section left, and a lane was building to it. They are on Bob's review list, and he may change
  any of them.

## What changed in the spec
All in `SPEC-xiu-surface.md`.
- **"Writing", a new bullet "Which failure answers".** A batch is checked in two passes, and the first failing item in
  the list answers.
  1. Every item's paths are checked: the root, the walls, records left outside the walls, and each move's destination.
     Ting is asked only after that, and only if an item is an `edit`.
  2. The items are planned in order.
- **"Paths, links and folders":**
  - **"Paths as given", a new bullet.** A path that is empty, absolute, names the root, or has a `..` part is refused.
    A reason names paths relative to the root.
  - **"The root first":**
    - folders are followed from the root down, and the first link leading outside decides;
    - a link whose target is gone is judged by its own text;
    - a path through such a link is refused, hash or not;
    - deleting or moving a path that is itself a link does not follow it.
  - **Paths in an answer** are shown in plain form, never Windows' `\\?\` form.
  - **Links:**
    - a link's hash is the hash of `link:` and its text;
    - a given hash is checked against what is actually at the path;
    - moving a link moves the link, even when its target is gone or outside;
    - nothing at a path that was given a hash is stale (exit 4), and with no hash it is missing (exit 1).
  - **Walls:** a kept record's overlap counts every side of the record, in written and resolved forms. A link side counts
    at its own location.

## Why
- **One answer for one batch.** An agent fixes the item it is told about and calls again. If the same batch could
  answer different items on different runs, it would chase failures. Checking paths before anything else refuses a
  batch that reaches outside the repository or its walls without asking Ting or reading any file.
- **Paths relative to the root.** An agent names files the way the repository does. An absolute or `..` path is either
  a mistake or a way out, and the cli already refused both.
- **The root decides first, from the top.** Everything beyond a link that leaves the repository is outside it, and Xiu
  never looks there. If Xiu said "missing" or "dangling" about a folder out there, it would report on someone else's
  disk, and suggest a fix that cannot work. A dangling link's text lives in the repository, so reading it looks at
  nothing beyond the link.
- **Hashes say what the caller saw.** A hash given for a path is the caller's view of it. If nothing is there now, the
  view is out of date, so the answer is stale. The `link:` prefix keeps a link apart from a file holding only its text.
  A file whose bytes happen to read `link:` and a target is exactly the file the caller hashed, so it is taken as that
  file.
- **A link is acted on as a link.** Deleting and moving a link never reads through it, so its target may be anywhere.
- **Overlap errs toward refusing.** A record left by a killed run must not be written over. Comparing both the written
  and the resolved forms means neither spelling of a path can slip past it.
