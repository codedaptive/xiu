<img src="docs/assets/xiu-hero.png" alt="Code Chi Xiu: change code by name across files." width="100%">

<div align="center">

# Code Chi Xiu

### Change code by name, without reading whole files first.

[code-chi.ai/xiu](https://code-chi.ai/xiu) · [First run](#first-run) · [What it needs](#what-it-needs-and-what-it-touches) · [What ships first](#what-ships-first) · [Contribute](#contribute)

**Gamma: in active development, moving fast. Beta by 24 December 2026.**

</div>

To change ten lines, a coding agent reads the whole file, edits it, often reads it again, and the file then sits in
its context on every later turn. A rename across a codebase means a search, a dozen file reads and a dozen edits,
any of which can miss a reference or clip a longer name.

Code Chi Xiu (`ccxiu`) takes the symbol's name and the change, and touches nothing else. Every write is guarded by
the file's hash and lands whole or not at all. Xiu needs [Code Chi Ting](https://github.com/codedaptive/ting) to find
symbols: it does not work alone for the symbol commands.

**Honest status:** nothing is installable yet. The first release, `v0.1.0-gamma1`, is planned for 12 December 2026;
its install line and a full transcript go in this README the day it ships. No speed or token-saving figure is
published yet, because none has been measured. What exists today is on the `develop` branch: the file commands
`edit-file` and `write`, `serve --mcp`, and `stats`.

## First run

Today, from source on `develop` (about 20 seconds to build):

```sh
git clone -b develop https://github.com/codedaptive/xiu
cd xiu && cargo build --release -p cli
```

One real task, in a throwaway folder with a file `a.rs` that holds `"hello"`, run first as a dry run, then for real,
then again to show a refusal (output shortened: the `reason:` lines appear because Ting has not indexed this folder, and the
written run also prints that line, which is left out here):

```text
$ ccxiu edit-file a.rs --old-string '"hello"' --new-string '"hi"' --dry-run
edit-file: planned
file a.rs ae7339d768ce7b40cefb583c8d9863f16de8e6dc9aa9b0f0fe20d0f7f41e6ada
reason: the parse check was not run: ccting failed (exit 1): no CodeGraph index at /tmp/xiu-demo, run `ccting init` first
next: run it again without --dry-run to write it

$ ccxiu edit-file a.rs --old-string '"hello"' --new-string '"hi"'
edit-file: written
file a.rs ae7339d768ce7b40cefb583c8d9863f16de8e6dc9aa9b0f0fe20d0f7f41e6ada
[ccxiu] saved ≈ 0 tokens (estimate)
next: run ccting changed a.rs once Code Chi Ting answers, or let its watcher catch up

$ ccxiu edit-file a.rs --old-string '"hello"' --new-string '"yo"'
edit-file: refused
reason: old_string was not found in the file.
next: fix what the reason names and run it again; nothing was written     (exit 1)
```

The first command writes nothing; the second changes `"hello"` to `"hi"` and returns the file's new hash, so the
next edit needs no read; the third is refused because the text is already gone, and nothing is written.

Not shown yet: a rename across files with its diff, and a refusal on an ambiguous name. `rename` is not wired in
this build (`ccxiu: rename is not in this build yet`, exit 2), so it has no transcript to show.

**Remove it:** delete the cloned folder, and `~/.local/state/ccxiu/` if you want the local record gone too. Xiu
installs nothing else.

## What it needs and what it touches

| | |
|---|---|
| Platforms tested | macOS only. Linux and Windows are built for but not proven yet. |
| Required tools | A Rust toolchain and `git` to build; `make` for the checks. [Code Chi Ting](https://github.com/codedaptive/ting) (`ccting`) for every symbol command; `edit-file` and `write` run without it, with a note that the parse check was skipped. |
| Files it writes | Only the files you name or that a symbol command changes, each written whole or not at all. A multi-change `batch` keeps an undo record in `.xiu/batches/` in the repository (local, ignored by git); a run that is killed is put right from it on the next run. |
| Outside the repository | Reads `~/.config/ccxiu/config.toml` if it exists. Appends a record of calls and estimated tokens saved to `~/.local/state/ccxiu/savings.jsonl`; `ccxiu stats` sums it. The printed tokens-saved line is off unless you switch it on. |
| Network | None. Xiu makes no network calls. |
| Records it keeps | The two local files above and nothing else. It sends nothing anywhere. |

## What ships first

`ccxiu edit-file`, `ccxiu write`, `ccxiu serve --mcp` and `ccxiu stats` are wired on `develop` today. The first
release adds the symbol commands as they are finished. Every command takes `--dry-run`, which writes nothing and
returns what it would change.

The rule for the symbol commands, once wired: a rename updates the references Ting resolves to the symbol, no more,
and is refused with the reason, changing nothing, when the name is ambiguous or a change cannot be made safely.

Planned, not yet in the binary: `edit`, `rename`, `move`, `inline`, `delete`, `batch` and `undo`. Their contract is
in `docs/spec/SPEC-xiu-surface.md`; read the code, not the spec, for what is built.

## Part of Code Chi, works with MOOT

Xiu is one of the [Code Chi](https://code-chi.ai) tools for teams of coding agents:

| Tool | What it does |
|---|---|
| [Code Chi Ting](https://github.com/codedaptive/ting) | Reads the code and graphs it |
| [Code Chi Tao](https://github.com/codedaptive/tao) | Checks the code for lint against standards |
| [Code Chi Jin](https://github.com/codedaptive/jin) | Proves the code via tests and receipts |
| [Code Chi Wuji](https://github.com/codedaptive/wuji) | Keeps agents apart and lands their work in plain git |
| **Code Chi Xiu** | Changes code by name |
| [Code Chi Dan](https://github.com/codedaptive/dan) | Runs a standing team of agents |
| [ccvcslib](https://github.com/codedaptive/ccvcslib) | The git library |
| [MOOT](https://github.com/codedaptive/mootx01-ce) | The memory layer for coding agents |

Xiu needs Ting for the symbol commands and nothing from the others. MOOT keeps what your agents learn from one
session to the next. A MOOT-aware mode, in which Xiu files its edits, refusals and renames in MOOT so a team can see
its trends, is coming.

## Contribute

Xiu is moving fast and help is welcome. The specification is in `docs/spec/`, and `docs/spec/CHARTER-xiu.md` wins
where any file disagrees. Work on the `develop` branch: type-check with `make check`, run the unit tests with `make test`, and open an issue or a pull request.
