# 0018: ting exports one teardown of a private Ting state folder, for tests only

- Date: 2026-12-17
- Decided by: Designer-Xiu, while Bob was away, on the orchestrator's request (Orc #2828) after the docs review of
  ting's change found the surface unnamed (fix-forward xqsyklyzsuusrqtsqstxlqlnpmoqtwus#3). It is on Bob's review
  list.

## What changed in the spec
`SPEC-xiu-surface.md`, "Zone promises: ting": a new section, "Test support". It names `teardown_state_dir` and
`TeardownReport`, behind the `test-support` feature that only tests turn on. It says when the stop runs, when the
folder is removed or kept, and what the report holds.

## Why
- **One teardown, in the lowest crate that covers its callers.** ting's own tests, cli's accept tests and the
  integration tests all run `ccting` under a private state folder and must stop its server before removing the folder.
  A copy in each would drift. ting is the only crate that talks to Ting (product.md), and the house design rule puts a
  shared function in the lowest crate its callers reach, so it lives in ting (Orc #2523).
- **Test surface, not product surface.** `ccxiu` never tears down a Ting server, so the feature keeps it out of the
  binary. It is still public between crates, so the spec names it: a test in another crate builds against it.
- **Stop through Ting, never by pid.** The stop goes through `ccting daemon --stop` with `CCTING_STATE_DIR` set on
  that command only. A pid read from a file may name another process by the time it is read, and a stop under another
  state folder reaches another server, which Ting refuses.
- **A marker left behind keeps the folder.** Removing the folder under a running server hides the server, which then
  holds its files until it exits. Keeping the folder and failing the test names the leak where it happened.
