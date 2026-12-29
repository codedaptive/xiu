<img src="docs/assets/xiu-hero.png" alt="Code Chi Xiu. Edit a symbol by name." width="100%">

<div align="center">

# Code Chi Xiu

### Change a file without reading it first: `edit-file`, `write`, `batch` and `undo`.

[First run](#first-run) · [Why not the harness's own edit](#why-not-the-harnesss-own-edit) · [What it needs and what it touches](#what-it-needs-and-what-it-touches) · [What ships first](#what-ships-first) · [Status](#status) · [Contribute](#contribute)

**Current workspace version: 1.1.0.**

[![release](https://img.shields.io/github/v/release/codedaptive/xiu?label=release&color=success)](https://github.com/codedaptive/xiu/releases)
![platforms](https://img.shields.io/badge/platforms-macOS%20arm64%20%7C%20Linux%20%7C%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

</div>

To change ten lines, a coding agent reads the whole file, edits it, often reads it again, and the file then sits in
its context on every later turn. Code Chi Xiu (`ccxiu`) takes the change and the file's last hash instead, checks
that a source file still parses, writes the change whole or not at all, and returns the new hash so the next edit
needs no read. It also edits, renames, deletes, moves and inlines code by name across files.

## First run

Build it from source on the `develop` branch with a stable Rust toolchain. The parse check uses [Code Chi Ting](https://github.com/codedaptive/ting):
install `ccting` and run `ccting init` once in your repository.

```sh
git clone -b develop https://github.com/codedaptive/xiu
cd xiu
cargo build -p cli --bins        # the binary is target/debug/ccxiu
```

One real task: bump a version string without reading the file. This is the output of the build at commit `63d9603`,
in a fresh git repository indexed with `ccting init` (Code Chi Ting 0.1.0):

```text
$ ccxiu edit-file src/lib.rs --old-string '"0.1.0"' --new-string '"0.2.0"' --dry-run
edit-file: planned
file src/lib.rs d2458269255fcdf8f0eafe6438f32c7dd56d83b233c9c04d08256fad4e420f2f
next: run it again without --dry-run to write it

$ ccxiu edit-file src/lib.rs --old-string '"0.1.0"' --new-string '"0.2.0"'
edit-file: written
file src/lib.rs d2458269255fcdf8f0eafe6438f32c7dd56d83b233c9c04d08256fad4e420f2f
next: pass new_hash as base_hash on your next change to this file

$ ccxiu edit-file src/lib.rs --old-string "VERSION" --new-string "V" --base-hash 0000…0000
edit-file: stale
reason: The file's hash is d2458269255fcdf8f0eafe6438f32c7dd56d83b233c9c04d08256fad4e420f2f, not the base_hash 0000…0000 that was given.
next: read the file again and pass its new hash as base_hash; nothing was written
```

The first call writes nothing and shows the hash the file would have; the second writes it and passes the parse
check; the third is refused with exit 4, because the hash it was given is not the file's, and nothing is written. An
edit that would leave the file unparseable is refused the same way (exit 1). If Ting reports that it does not parse
but gives no errors, the refusal says `<path> would not parse` without a line number. Add `--json` for one JSON answer.

To remove it, delete the `xiu` folder, and `~/.local/state/ccxiu` if you want its records gone too.

## Why not the harness's own edit

A harness's built-in edit tool makes the agent read the file first. Measured on a 415-line, 20,742-byte Rust file
(`crates/cli/tests/surface/file_verbs.rs` from this repository at commit `bc0ea6d`, copied into a throwaway
repository) for a one-line change, with the `ccxiu` built at commit `63d9603`:

| | Bytes the agent takes in |
|---|---|
| Read the file, then the harness's edit | 20,742 for the read, then the edit's reply |
| `ccxiu edit-file` with no read | 166, the whole answer |

The edit request itself is the same size either way. With the returned hash, the next change to that file needs no
read either.

## What it needs and what it touches

- **Platforms:** macOS on Apple Silicon (arm64), Linux and Windows. The release installer refuses Intel Macs;
  on Apple Silicon it selects arm64 even when run from a Rosetta shell. Linux and Windows x86_64 releases remain available.
- **Required tools:** a stable Rust toolchain to build it. [Code Chi Ting](https://github.com/codedaptive/ting)
  (`ccting` on the `PATH`) for the parse check and for commands that work by name. Without it, `edit-file`,
  `write`, `batch`, `undo` and `stats` still work and say in their answer that the parse check was not run.
- **Files it writes:** only the files you name, inside the repository; each write is atomic. A batch keeps its undo
  record in `.xiu/batches/` in the repository, and writes `.xiu/.gitignore` (containing `*`) so git ignores the
  folder.
- **Network use:** none. It runs `ccting` on the same machine.
- **Local records it keeps:** one line per call in `~/.local/state/ccxiu/savings.jsonl` (an estimate of the tokens
  saved, summed by `ccxiu stats`). Its settings, if you make any, are in `~/.config/ccxiu/config.toml`.

## What ships first

The workspace carries these file-editing commands:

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

The symbol commands are `edit <symbol>` (one function or type by name), `rename`,
`delete --cascade`, `move` and `inline`. Each changes only the references Ting verifies, lists name-only places without changing them,
and refuses an ambiguous name or an incomplete answer.

## Status

As of 2026-12-29, Ting answers `move` and `inline` queries only for Rust and Python. It does not yet report Go
module boundaries or SwiftPM target boundaries.

At commit `63d9603`, all 10 acceptance checks for the first release pass: edit chains, stale hashes, line endings,
dry runs, all-or-nothing batches, recovery after a kill, undo, every exit code, and the tokens-saved records. The
specification is in `docs/spec/`.

## Part of Code Chi

Xiu is one of the [Code Chi](https://code-chi.ai) tools for teams of coding agents:

| Tool | Program | What it does |
|---|---|---|
| [Code Chi Ting](https://github.com/codedaptive/ting) | `ccting` | Reads the code and graphs it |
| [Code Chi Tao](https://github.com/codedaptive/tao) | `cctao` | Checks the code for lint against standards |
| [Code Chi Jin](https://github.com/codedaptive/jin) | `ccjin` | Skips tests that already passed on the same inputs, with a receipt for each run |
| [Code Chi Wuji](https://github.com/codedaptive/wuji) | `ccwuji` | Keeps agents apart and lands their work in plain git |
| **Code Chi Xiu** | `ccxiu` | Edits code across files, checked before it writes |
| [Code Chi Dan](https://github.com/codedaptive/dan) | `codeteam2` (`ccdan` is coming) | Runs a standing team of agents |
| [ccvcslib](https://github.com/codedaptive/ccvcslib) | a library | The git library |

Xiu needs Ting; Dan needs Wuji.

Works with [MOOT](https://github.com/codedaptive/mootx01-ce).

## Contribute

The specification is in `docs/spec/`, and `docs/spec/CHARTER-xiu.md` wins where any file disagrees. Type-check with
`make check`, run the unit tests with `make test`, and open an issue or a pull request.
The tested conditions and their tests are listed in [`crates/ting/CONDITIONS.md`](crates/ting/CONDITIONS.md),
[`crates/refactor/CONDITIONS.md`](crates/refactor/CONDITIONS.md) and
[`crates/cli/CONDITIONS.md`](crates/cli/CONDITIONS.md).
