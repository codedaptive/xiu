# 0005: `ccxiu install` and `ccxiu uninstall`

- Date: 2026-12-11
- Status: accepted, not built; built after the 12-12 gamma.
- Decided by: Bob, through creator #1659: "yes, Xiu needs an installer ... 'ccxiu install' like the other Code Chi
  tools: binary in ~/.local/bin, then per harness, asking each and changing nothing without a yes: Claude Code,
  Codex, Grok Build (CLI and desktop both read ~/.grok; use grok mcp add for the MCP server, skill in
  ~/.grok/skills/ccxiu/), no Cursor. Wires 'ccxiu serve --mcp' as the MCP server and installs Xiu's skill so an agent
  knows when to reach for it; 'ccxiu uninstall' reverses all of it. Use ccvcslib's codechi-install crate (M19) when it
  ships rather than writing your own." Bob dropped Cursor and added Grok Build in creator #1653.

  Designer-Xiu wrote the rest while Bob was away, following `ccjin install` (Jin SPEC-jin section 16, ADR 0047) and
  `cctao install` (Tao SPEC-cli WO-cli-4). It is on Bob's review list, and he may change any of it. Orc-Xiu (#1663)
  and creator (#1667) checked on this Mac that `grok mcp add` takes a stdio command server.

## What changed in the spec
- **`SPEC-xiu-surface.md`, "Commands":** `install` and `uninstall` are CLI only.
- **`SPEC-xiu-surface.md`, new section "Install":**
  - where the binary goes;
  - the harnesses offered, and what each yes writes;
  - the install record;
  - uninstall;
  - the exit codes.
- **`ACCEPT-xiu.md`, new item A27:** install and uninstall run in a temporary home against stand-in harness programs.

## Why
- **An agent cannot reach Xiu until its harness knows about it.** A binary on disk is not a tool any harness offers,
  and no agent knows when to prefer it over the harness's own edit. The MCP entry gives the harness the tools, and
  the skill tells the agent when to reach for them.
- **The same shape as the other tools.** The binary goes in the user's own bin folder, with no root, no link and no
  second name. Each harness is offered, never required. Uninstall removes what install placed and nothing else.
- **One yes per harness.** Bob's earlier order: the installer asks per harness and changes nothing without a yes.
- **The harness's own command where it has one.** `grok mcp add` (Bob, #1653) and its kin keep Xiu out of each
  harness's settings format, which changes without notice.
- **CLI only.** An agent has no business installing or removing its own tools in the middle of a session.
- **`codechi-install`.** Every Code Chi tool needs the same harness wiring. One shared crate keeps the list of
  harnesses the same across tools, so dropping Cursor or adding a harness happens in one place. The cli crate takes
  it as a dependency when it ships; it is the cli crate's one dependency outside the workspace for this.

## Considered and left out
- **Cursor.** Dropped by Bob (#1653). Install never writes `~/.cursor`, even though the Grok Build app's bundle still
  says Cursor.
- **Wiring the harnesses from `serve --mcp`.** It would change a user's harness without a yes.
- **Removing the tokens-saved record and the config on uninstall.** Install did not place them; they are the user's
  history and choices.
