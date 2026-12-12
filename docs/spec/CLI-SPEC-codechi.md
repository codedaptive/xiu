# Code Chi CLI & Suite Specification (v0.2)

v0.2, 2026-11-24: §4 exit codes amended at Bob's choice. 0, 1 and 2 are shared and 127 belongs to the launcher; codes 3 and up are each tool's own. v0.1 is in `loop1/`.

## 1. Purpose & Design Goal

**Code Chi** (`codechi`) is a modular suite of standalone Unix-style developer tools designed for both human engineers and coding agents. Each tool is a small, single-purpose binary (`ccdan`, `ccting`, `cctao`, `ccjin`, `ccwuji`) that is developed, versioned, and shipped independently, and can be run either directly or through a thin plain-English launcher (`codechi <verb>`).

* **Small standalone tools:** Every tool is an independent binary (`cc*`) that does one job well and can be installed, upgraded, or invoked directly.
* **Plain-English launcher:** Humans and agents who do not want to memorize tool names can run `codechi <verb>` (e.g., `codechi graph`, `codechi test`) to dispatch directly to the matching binary.
* **Collision-free:** Standalone binaries use the `cc*` prefix (`ccdan`, `ccting`, `cctao`, `ccjin`, `ccwuji`) and the launcher is `codechi` (never bare `cc`, which shadows `/usr/bin/cc`). Humans may alias `chi="codechi"`; agents invoke either `codechi <verb>` or the direct `cc*` binary.

---

## 2. Suite Map

| Product Name | Direct Binary | Launcher Command | Origin | Role | Replaces |
| --- | --- | --- | --- | --- | --- |
| **Code Chi** | `codechi` | `codechi <verb>` | *Qi* (flow) | Umbrella product and thin subcommand launcher | `forge` |
| **Code Chi Dan** | `ccdan` | `codechi team` | *Dantian* (center) | Harness holding the team, workflow, and orchestration | Earlier team harness |
| **Code Chi Ting** | `ccting` | `codechi graph` | *Ting Jin* (sensing/reading structure) | Reads and inspects the codebase | `tessera` |
| **Code Chi Tao** | `cctao` | `codechi rules` | *Tao* (standard / way) | Checks and hardens code against rules | `temperare` |
| **Code Chi Jin** | `ccjin` | `codechi test` | *Jin* (trained force) | Proves code holds by running tests and builds | `tensile` |
| **Code Chi Wuji** | `ccwuji` | `codechi git` | *Wuji* (undivided whole) | Joins agents' work into one clean git history | `mortar` |
| **Code Chi Xiu** | `ccxiu` | `codechi edit` | *Xiu* (trim, repair; the "cultivate" of xiulian) | Changes code by symbol: edit, rename, move, inline, delete, batch | (new, 2026-11-28) |

**Lifecycle rule for Code Chi Dan:** `ccdan` is specified and shipped as a complete standalone product. It orchestrates the work that builds the next version of `codechi`, and its capabilities fold into `codechi` over time without changing the `codechi team` / `ccdan` command surface.

---

## 3. Launcher Mechanics

`codechi` is a thin executable with no tool-specific business logic:

1. **Resolution:** Running `codechi <verb> [args...]` maps the plain-English verb to its standalone binary (`team` → `ccdan`, `graph` → `ccting`, `rules` → `cctao`, `test` → `ccjin`, `git` → `ccwuji`, `edit` → `ccxiu`) and resolves that binary in the user's `$PATH` (checking the directory containing `codechi` first, then standard `$PATH` order).
2. **Handoff:** `codechi` replaces its own process (`execve`) with the target `cc*` binary, forwarding `argv`, `stdin`, `stdout`, `stderr`, environment variables, and the exit code unchanged.
3. **Unknown verb or missing binary:** If the verb is unknown or its binary is not found, `codechi` prints a concise error to `stderr` listing installed commands and exits `127`.
4. **Dynamic help:** Running `codechi --help` (or bare `codechi`) checks installed `cc*` binaries, queries each with `--describe` (with a 200ms timeout), and prints a single-screen command table.

---

## 4. Shared Tool Contract

Every `cc*` binary must implement the following baseline interface so coding agents can switch between tools without guessing flags:

### Required Flags

* `--help` / `-h` — Concise usage, subcommands, and examples.
* `--describe` — Prints a single plain-text line (`<tool>: <one-line purpose>`) and exits `0`. Used by `codechi --help`.
* `--version` — Prints `<binary> <semver>` and exits `0`.
* `--json` — Emits machine-readable JSON to `stdout` (one JSON object or newline-delimited JSON). Human-readable output is default when attached to a TTY.
* `--quiet` / `-q` — Suppresses non-essential progress output.
* `--repo <path>` — Targets a repository other than the current working directory.

### Streams & Environment

* **`stdout`:** Primary command output only (safe to pipe or parse with `--json`).
* **`stderr`:** Diagnostics, warnings, progress, and errors.
* **Environment variables:** Shared config passes through `CODECHI_REPO`, `CODECHI_FORMAT` (`text` | `json`), and `CODECHI_NO_COLOR=1`.

### Standard Exit Codes

Three codes mean the same thing in every tool, and the launcher adds a fourth:

| Code | Meaning |
| --- | --- |
| `0` | Success, and the only code that means clean (checks pass, tests proven, work joined) |
| `1` | The tool's main failure (a broken rule in `cctao`, a failed test in `ccjin`, a merge conflict in `ccwuji`) |
| `2` | Usage or configuration error (invalid flags, missing repo, a bad rule or check file) |
| `127` | Target binary not installed or not found on `$PATH` (launcher only) |

Codes `3` and up belong to each tool, which lists them in its `--help` and its charter. A tool uses them for every outcome that is neither success nor its main failure, such as a linter that is not installed, a test that hung, or a commit with no proof, so that no such outcome is ever read as clean. When several apply, the tool documents which code wins.

---

## 5. Coding Agent Ergonomics

* **Single discovery call:** An agent that loses context mid-session recovers the entire suite by running `codechi --help`.
* **Granular permissioning:** Agent harnesses can allowlist read-only tools (`ccting *` / `codechi graph *`, `cctao *` / `codechi rules *`), allow test execution (`ccjin *` / `codechi test *`), and gate history-mutating tools (`ccwuji *` / `codechi git *`) independently.
* **Prompt snippet:** System prompts or `AGENTS.md` files only need one block:

```text
Tools: run `codechi --help` to list installed tools.
- `codechi graph` (`ccting`)  read/inspect code
- `codechi rules` (`cctao`)   check against rules
- `codechi test`  (`ccjin`)   run and prove code
- `codechi git`   (`ccwuji`)  join work into one history
- `codechi team`  (`ccdan`)   team harness / orchestration
Use `--json` for structured output.
```
