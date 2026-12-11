# 0002: The MOOT-aware mode

- Date: 2026-12-10
- Decided by: Bob, who required the mode for every tool through creator (#283): "all the tools should become moot
  aware mode that can log agentic trends and states into moot". He also set its frame:
  - off by default;
  - switched on in the tool's own config or by an environment variable;
  - it reaches MOOT through MOOT's own CLI or MCP, called only when the mode is on and MOOT is present;
  - the tool works exactly as before without MOOT;
  - tests need no MOOT running.

  Designer-Xiu designed the rest while Bob is away, following Tao (ADR 0029) and Jin (ADR 0043). It is on Bob's review
  list, and he may change any of it.

## What changed in the spec
- **`SPEC-xiu-surface.md`, new section "MOOT-aware mode":**
  - the switch;
  - the events that file a memory;
  - the daily trend;
  - the memory's JSON;
  - what is never sent;
  - the `mootx01` call;
  - that nothing changes without MOOT;
  - the owning crate (cli).
- **`ACCEPT-xiu.md`, new item A26:** the mode proved with a stand-in `mootx01`, so no test needs MOOT running.

## Why
- **What a team learns from Xiu.** Each answer shows one call. No single answer shows the pattern over weeks, such as:
  - the edit agents keep sending with text that is not there;
  - the files that keep changing under them (stale);
  - the refusals `inline` keeps hitting;
  - how often Ting could not answer;
  - the batches that had to be recovered.

  Those are Xiu's "agentic trends and states".
- **Events only where something happened,** as in Jin. Most calls are clean writes, and a memory for each would bury
  MOOT. The daily summary from the tokens-saved record counts the clean work without a second count that could
  disagree with `stats`.
- **No paths, no text.** A memory may leave the repository. Kinds, counts and file extensions show the trend without
  carrying code or names out.
- **MOOT's command line, not its MCP server.** One `mootx01 query file_memory` call does it, with no JSON-RPC client
  inside `ccxiu`. This is the same choice Tao and Jin made.
- **Exactly as before.** The answer and the exit code are settled before anything is filed. A failure is silent, and
  the 5-second limit bounds the only cost, which is time.
- **In the cli crate.** It alone knows when a call is over, and putting the mode there changes no crate's
  dependencies (Orc-Xiu #285).

## Considered and left out
- **A line saying the mode is on but MOOT is missing.** It would change the output, which Bob's frame forbids.
- **A queue for memories that failed to file.** The trend is rebuilt from the tokens-saved record, so a lost event
  costs one detail, never the pattern.
- **One memory per call, as Tao files.** A `cctao check` is a run that is worth recording. Xiu makes many small calls,
  so it follows Jin.
