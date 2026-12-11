<img src="docs/assets/xiu-hero.png" alt="Code Chi Xiu: change code by name." width="100%">

<div align="center">

# Code Chi Xiu

### Change code by name.

[First run](#first-run) · [What it needs and what it touches](#what-it-needs-and-what-it-touches) · [What ships first](#what-ships-first) · [Status](#status) · [Contribute](#contribute)

**Gamma: in active development. First release 12 December 2026; beta by 24 December 2026.**

</div>

To change ten lines, a coding agent reads the whole file, edits it, often reads it again, and the file then sits in
its context on every later turn. Code Chi Xiu (`ccxiu`) takes the change and the file's last hash instead, writes
the change whole or not at all, and returns the new hash so the next edit needs no read. The symbol commands change
the references [Code Chi Ting](https://github.com/codedaptive/ting) verifies, list the places that only match by
name without changing them, and refuse an ambiguous name or an incomplete answer.

## First run

There is no release to install until 12 December 2026, so today you build it from source on the `develop` branch,
where the code is (a stable Rust toolchain):

```sh
git clone -b develop https://github.com/codedaptive/xiu
cd xiu
cargo build -p cli --bins        # the binary is target/debug/ccxiu
```

One real task: bump a version string without reading the file. This is the output of the build at commit `017aa3c`
on macOS, in a fresh git repository with no Ting index (the repository's path is shortened to `<repo>`):

```text
$ ccxiu edit-file app.toml --old-string "0.1.0" --new-string "0.2.0" --dry-run
edit-file: planned
file app.toml 5824660dfdeab9bf3325439f7f04fa368f4472e3208a0738ed4a60c0bd8c0d4f
reason: the parse check was not run: ccting failed (exit 1): ✗ no CodeGraph index at <repo> — run `ccting init` first
next: run it again without --dry-run to write it

$ ccxiu edit-file app.toml --old-string "0.1.0" --new-string "0.2.0"
edit-file: written
file app.toml 5824660dfdeab9bf3325439f7f04fa368f4472e3208a0738ed4a60c0bd8c0d4f
reason: the parse check was not run: ccting failed (exit 1): ✗ no CodeGraph index at <repo> — run `ccting init` first; Code Chi Ting was not told of the change: ccting failed (exit 1): ✗ no CodeGraph index at <repo> — run `ccting init` first
next: run ccting changed app.toml once Code Chi Ting answers, or let its watcher catch up

$ ccxiu edit-file app.toml --old-string "demo" --new-string "demo2" --base-hash 0000…0000
edit-file: stale
reason: The file's hash is 5824660dfdeab9bf3325439f7f04fa368f4472e3208a0738ed4a60c0bd8c0d4f, not the base_hash 0000…0000 that was given.
next: read the file again and pass its new hash as base_hash; nothing was written
```

The first call writes nothing; the second writes the file and prints its new hash; the third is refused with exit 4
because the hash it was given is not the file's, and nothing is written. Add `--json` for one JSON answer.

To remove it, delete the `xiu` folder, and `~/.local/state/ccxiu` if you want its records gone too.

## What it needs and what it touches

- **Platforms tested:** macOS on Apple silicon. Windows has a test run on every acceptance pass and is not green
  yet; Linux is not tested yet.
- **Required tools:** a stable Rust toolchain to build it. [Code Chi Ting](https://github.com/codedaptive/ting)
  (`ccting` on the `PATH`) for `edit`, `rename`, `move`, `inline` and `delete`, and for the parse check;
  `edit-file`, `write`, `batch` (without symbol edits), `undo` and `stats` work without it, and say in their
  answer when the parse check was not run.
- **Files it writes:** only the files you name, inside the repository; each write is atomic. A batch keeps its undo
  record in `.xiu/batches/` in the repository, and writes `.xiu/.gitignore` (containing `*`) so git ignores the
  folder.
- **Network use:** none. It runs `ccting` on the same machine.
- **Local records it keeps:** one line per writing call in `~/.local/state/ccxiu/savings.jsonl` (an estimate of the
  tokens saved, summed by `ccxiu stats`). Its settings, if you make any, are in `~/.config/ccxiu/config.toml`.

## What ships first

The 12 December 2026 release carries these commands. Their acceptance checks pass today, except the tokens-saved
count that `stats` sums, which is being fixed (see [Status](#status)):

| Command | What it does |
|---|---|
| `ccxiu edit-file <path>` | Replaces an exact string in any file, with no read first |
| `ccxiu write <path>` | Creates or overwrites a whole file |
| `ccxiu batch --items <json>` | Applies several changes as one: all of them or none, with an undo record |
| `ccxiu undo <batch_id>` | Restores every file of a finished batch |
| `ccxiu stats` | Sums the recorded tokens-saved estimates per repository |
| `ccxiu serve --mcp` | The same commands as MCP tools, prefixed `xiu_` |

Every command takes `--dry-run`, which writes nothing and answers as a real run would. Exit codes: 0 done, 1 refused,
2 the command could not be read, 3 Ting is not available, 4 stale, 5 the disk failed with nothing left half-written.

**Built next, not in the first release:** `edit <symbol>` (one function or type by name), `rename`, `move`,
`inline` and `delete --cascade`. Each changes only the references Ting verifies, lists name-only places
without changing them, and refuses an ambiguous name or an incomplete answer.

## Status

On macOS at commit `017aa3c`, 9 of the 10 acceptance checks for the first release pass (edit chains, stale hashes,
line endings, dry runs, all-or-nothing batches, recovery after a kill, undo, every exit code); the tokens-saved
count is being fixed. The Windows run is not green yet. The specification is in `docs/spec/`.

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

Xiu needs Ting for its symbol commands; it needs nothing from the others. MOOT keeps what your agents learn from one
session to the next. A MOOT-aware mode, in which Xiu files its edits, refusals and renames in MOOT, is specified and
not built yet.

## Contribute

The specification is in `docs/spec/`, and `docs/spec/CHARTER-xiu.md` wins where any file disagrees. Type-check with
`make check`, run the unit tests with `make test`, and open an issue or a pull request.
