<img src="docs/assets/xiu-hero.png" alt="Code Chi Xiu: rename, move and edit code across every file at once. One command, every reference updated." width="100%">

<div align="center">

# Code Chi Xiu

### Change code by name. One command, every reference updated.

[code-chi.ai/xiu](https://code-chi.ai/xiu) · [What it does](#what-it-does) · [Status](#status) · [Try what exists](#try-what-exists) · [Contribute](#contribute)

**Gamma: in active development, moving fast. Full beta before Christmas.**

</div>

To change ten lines, a coding agent reads the whole file, edits it, often reads it again, and the file then sits in
its context on every later turn. A rename across a codebase means a search, a dozen file reads and a dozen edits,
any of which can miss a reference or clip a longer name.

Code Chi Xiu (`ccxiu`) takes the symbol's name and the change, and touches nothing else. It edits one function or
type, renames, moves, inlines or deletes code across files, and writes several changes as one, without the agent
reading whole files first. Every write is guarded by the file's hash, lands whole or not at all, and, when Ting is
there to check it, must still parse.

## What it does

| Command | What it does |
|---|---|
| `ccxiu edit <symbol>` | Replaces one symbol's source, given its old and new text; keeps the file's line endings |
| `ccxiu edit-file <path>` | Replaces an exact string in any file (source, config, docs) with no read first |
| `ccxiu write <path>` | Creates or overwrites a whole file |
| `ccxiu rename <symbol> <new>` | Renames a symbol and every reference to it across files; whole identifiers only |
| `ccxiu move <symbol> <file>` | Moves a symbol to another file, rewriting references and imports |
| `ccxiu inline <symbol>` | Replaces every call of a one-statement function with its body |
| `ccxiu delete <symbol>` | Removes code nothing reaches, and with `--cascade` whatever that leaves unreached |
| `ccxiu batch` | Applies several edits, moves and deletes as one change, with an undo record |

Every command takes `--dry-run`, which writes nothing and returns exactly what would change.

**What Xiu is built to guarantee:** a write carries the hash of the file as the caller last saw it and is refused if the file
changed; every success returns the new hash, so the next edit needs no read. A change Xiu cannot make safely is
refused with the reason and changes nothing. It is built to work the same on macOS, Linux and Windows; the Windows run is not proven
yet.

## Status

Xiu is gamma. It is being built now on [Code Chi Ting](https://github.com/codedaptive/ting)'s shipped symbol, parse
and change answers. Its first release, with the commands that work, the one-line installer and Homebrew, is the
team's next milestone; full beta comes before Christmas. Today the source builds (`make check`) and its unit tests run with `make test`; nothing is installable yet, and the commands below are
what the first release brings.

There is no install command yet. The first release brings `ccxiu` with the one-line installer, Homebrew and a
five-minute walkthrough, like the other Code Chi tools.

## Try what exists

```sh
git clone https://github.com/codedaptive/xiu
cd xiu
make check
make test
```

Xiu needs Code Chi Ting for the symbol commands; `edit-file` and `write` work without it.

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
where any file disagrees. Type-check with `make check`, run the unit tests with `make test`, and open an issue or a pull request.
