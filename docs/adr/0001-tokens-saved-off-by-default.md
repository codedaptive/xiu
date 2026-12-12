# 0001: The tokens-saved line is off by default, always recorded, and summed by `stats`

- Date: 2026-12-10
- Decided by: Bob, through creator (#467, #469, #471), as a requirement for every Code Chi tool. Four blind
  reviewers, in two rounds, called the line's "tell the user" text a dealbreaker. Bob's order: "Off by default. It
  prints only when switched on: a setting in the tool's own config, or a public environment variable named for the
  tool ... CODETEAM_SESSION keeps switching it on for our teams so nothing changes for them" (creator #466);
  "Remove every instruction to the agent"; "the line is a plain output string"; "the report goes in the tool's
  'stats' command"; "the tool always records the tokens-saved estimate for every call, on or off"; "the toggle ...
  controls only whether the savings line is printed in the output". He also wrote: "Xiu prints no line yet: build it
  this way from the start." Designer-Xiu wrote the details below while Bob is away. They are on his review list, and
  he may change any of them.

## What changed in the spec
- **`MISSION-xiu.md`, "Tokens saved".** The old rules said the line was always printed in an agent session and
  nothing was counted outside one. They now point to the new section of the surface spec.
- **`SPEC-xiu-surface.md`:**
  - **Commands:** a new `stats` / `xiu_stats` row.
  - **Answer:** the line rule now points to the new section.
  - **New section "Tokens saved":**
    - the record: what is written, where, and its 16 MiB bound;
    - the estimate;
    - the switch and the order in which its settings are read;
    - the line's exact text;
    - `stats`.
- **`ACCEPT-xiu.md`, A9.** "Counts nothing when `CODETEAM_SESSION` is unset" is gone. A9 now proves three things:
  - every call is recorded;
  - the line is off by default and follows its switch;
  - `stats` sums the record.

## Why
- **Off by default, with no instruction to the agent.** These are Bob's words, above.
- **Every call is recorded, including one that saves nothing.** Bob's words are "the tokens-saved estimate for every
  call". A call that writes nothing (a refusal, a dry run) has an estimate of 0. Recording it lets `stats` count the
  calls as well as the tokens. Exit 2 is the one exception, because the command was never read, as in Tao.
- **The same switch order as Tao and Jin:**
  1. the tool's variable;
  2. the tool's config;
  3. a codeteam session.

  `CODETEAM_SESSION` keeps the line on for Bob's teams, as he asked, so nothing changes for them.
- **`stats` is an MCP tool too.** `SPEC-xiu-surface.md` makes every command both a CLI verb and an MCP tool.

## What the code must change
- `crates/cli/src/savings/count_savings.rs` logs only written answers, and its help text says "A dry run records
  nothing". The spec now records every call that was read, at 0 when nothing was written. That is a fix-forward for
  the cli lane.
