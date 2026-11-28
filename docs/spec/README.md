# Code Chi Xiu: the start pack

Written 2026-11-28 by Bob's Claude chat session, signed as mine. Bob: "author the complete set of document need to build the team and to start the mission". The charter is Bob's named tool: "xiu is the new tool; it get's a charter based on exactly this set of edit tools" (Gortex's).

Read the files in this order. Where they disagree, the charter wins.

| File | For | What it holds |
|---|---|---|
| `../CHARTER-xiu.md` | everyone | What Xiu is, does, does not do, and what is always true |
| `MISSION-xiu.md` | the team | Decisions already made, the steps in order, what done means |
| `SPEC-xiu-surface.md` | the team | Every command and MCP tool, its arguments, its JSON answer, its exit codes |
| `SPEC-ting-xiu.md` | the team, and team Tessera | What Xiu asks Code Chi Ting and what Ting answers. Ting builds to it |
| `ACCEPT-xiu.md` | the team, Kong, Nagatha | What `make accept` proves |
| `SETUP-xiu-team.md` | creator | The repository, the manifest, the lanes, the seats, the files every folder gets, and the start message |

Also binding: `../CLI-SPEC-codechi.md` v0.2 (the shared flags and exit codes), the small-files rule, and the catalog as it stands (a rule is made only on Bob's "make this a rule").

The source design is Gortex (github.com/zzet/gortex, Apache-2.0), checked out at `~/devlop/3rdParty/gortex`. Its edit tools are at `docs/mcp.md` L368-375 and L662, and the code is in `internal/mcp/tools_edit*.go`, `batch_transaction*.go`, and `refactor*` / `move*`. Read it for the design. Write your own Rust. Where you copy code, keep its Apache-2.0 notice.
