<img src="docs/assets/xiu-hero.png" alt="Code Chi Xiu. Edit by text or symbol." width="100%">

<div align="center">

# Code Chi Xiu

### Edit the text you know or the symbol you name.

[Install](#install) · [Try an edit](#try-an-edit) · [Choose a command](#choose-a-command) · [Safety](#safety) · [MCP](#mcp) · [Part of Code Chi](#part-of-code-chi)

[![release](https://img.shields.io/github/v/release/codedaptive/xiu?label=release&color=success)](https://github.com/codedaptive/xiu/releases)
![platforms](https://img.shields.io/badge/platforms-macOS%20arm64%20%7C%20Linux%20%7C%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

</div>

Code Chi Xiu (`ccxiu`) lets you or a coding agent change a few lines without loading the whole file into the
conversation. Give it the text to replace, or use [Code Chi Ting](https://github.com/codedaptive/ting) to find
code by name. Xiu returns a hash for each file it writes. Pass that hash back to protect the next edit against
intervening changes.

## Install

**Signed releases.** Codedaptive signs Xiu's macOS binaries with Apple Developer ID and its Windows binaries
with Microsoft Authenticode. Apple also notarizes the macOS binaries. On macOS, Windows and Linux, you can
verify the Minisign signature on `checksums.txt` with [Codedaptive's public key](distribution/minisign.pub),
then compare your download's SHA-256 hash with the signed list.

**Homebrew**

```sh
brew tap codedaptive/codechi
brew install codedaptive/codechi/ccxiu
ccxiu --version
```

To remove the Homebrew installation, run `brew uninstall codedaptive/codechi/ccxiu`.

**Manual installation**

1. Choose the latest stable [Xiu release](https://github.com/codedaptive/xiu/releases). Download the archive
   for your system, `checksums.txt` and `checksums.txt.minisig`. On an Apple Silicon Mac, choose macOS arm64
   even if your shell runs under Rosetta.
2. Use Minisign and [the release key](distribution/minisign.pub) to verify the signature on `checksums.txt`.
   Compare the archive's SHA-256 with its entry in that file. Stop if either check fails.
3. Extract the archive into an empty folder. Put `ccxiu` (`ccxiu.exe` on Windows) in a directory on your `PATH`.
   Open a new terminal and run `ccxiu --version` to check which version your shell finds.

To remove a manual installation, delete just the executable you placed on `PATH`. Keep your repositories and
their undo records.

## Try an edit

This example needs a POSIX shell, Git, `mktemp` and `jq` (to read the hash from JSON). It creates a disposable
repository and never changes your working directory. You don't need Ting for this text edit.

```sh
(
  set -eu
  repo=$(mktemp -d)
  printf 'Example repository: %s\n' "$repo"
  git init -q "$repo"
  printf 'hello world\n' > "$repo/a.txt"

  ccxiu --repo "$repo" edit-file a.txt --old-string hello --new-string howdy --dry-run
  cat "$repo/a.txt"

  result=$(ccxiu --json --repo "$repo" edit-file a.txt --old-string hello --new-string howdy)
  hash=$(printf '%s\n' "$result" | jq -er '.files[0].new_hash')
  ccxiu --repo "$repo" edit-file a.txt --old-string world --new-string there --base-hash "$hash"

  code=0
  ccxiu --repo "$repo" edit-file a.txt --old-string there --new-string friend --base-hash "$hash" || code=$?
  printf 'Exit: %s\n' "$code"
  cat "$repo/a.txt"
)
```

The preview leaves `hello world` on disk. The first write gives you the hash of `howdy world`. The second
uses that hash and changes the file to `howdy there`. The last edit deliberately reuses the old hash. Even
though `there` still matches, Xiu reports `stale`, exits **4** and leaves `howdy there` unchanged. Remove the
printed temporary directory when you're done.

## Choose a command

**By file:** paths are relative to the repository. Use `--repo <path>` before the command to select it explicitly.

| Command | Effect |
|---|---|
| `edit-file <path> --old-string <old> --new-string <new>` | Replaces one match and preserves line endings. Use `--replace-all` to change every match. |
| `write <path> --content <text>` | Creates or replaces the **whole file**. To create only, pass the literal `--base-hash absent`. Omitting the flag allows overwrite. |
| `batch --items <json>` | Groups edits, file moves and file deletions into one change with an undo record. Symbol edits in a batch still need Ting. |
| `undo <batch_id>` | Restores a recorded batch, not an arbitrary earlier edit. |

**By symbol:** put `ccting` on `PATH` and run `ccting init` in the repository root to index it. Xiu asks Ting
for definitions and references. An indexed file alone does not guarantee that Ting can answer every operation.

| Command | Effect |
|---|---|
| `edit <symbol> --old-source <old> --new-source <new>` | Replaces the expected source within the named symbol. |
| `rename <symbol> <new_name>` | Updates the definition, verified references and matching test names. Review `unverified` for uses left unchanged. |
| `delete <symbol>` | Removes an unused symbol. Use `--cascade preview` to see what else becomes unused before choosing `--cascade apply`. |
| `move <symbol> <target_path>` | Moves a definition and adjusts references and imports. It can create a module and update other files. |
| `inline <symbol>` | Replaces eligible calls with the function body. Add `--delete` to request removal of the definition. |

Use `move` and `inline` with Rust or Python. Preview cross-file edits and review the changed paths before applying them.

## Safety

- **Preview and guard are different.** `--dry-run` previews a change without applying it. It does not lock the
  file. For a guarded edit, pass the last **written** `new_hash` as `--base-hash`. If it is stale, inspect what
  changed before retrying.
- **Check the parse result.** Ting provides syntax checks. A reported parse error stops the edit, even when
  Ting gives no line number. A text edit or whole-file write can proceed with a note that the parse check was
  not run. That is not a successful check. Parsing does not replace a build or tests.
- **Keep the batch record.** Xiu replaces files atomically and uses `.xiu/batches/` for undo and recovery after
  an interruption. These records can contain previous file contents. Xiu writes `.xiu/.gitignore` to keep them
  out of Git. Let recovery finish before making further changes.
- **Local records are separate from project changes.** `ccxiu stats` sums token-saving estimates from
  `~/.local/state/ccxiu/savings.jsonl`. Even previews can record a call. Optional settings live in
  `~/.config/ccxiu/config.toml`.

Use `ccxiu --help` for arguments or put `--json` before a command for a structured answer. Exit codes: **0** done
or planned, **1** refused, **2** invalid arguments, **3** required Ting support unavailable, **4** stale input,
**5** filesystem error.

## MCP

Configure your MCP client to launch `ccxiu serve --mcp` over standard input and output in the repository root.
Use `ccxiu` as the command and `["serve", "--mcp"]` as the arguments. The client process needs the same `PATH`
as your shell, including `ccting` for symbol operations.

For example, with `a.txt` containing `hello world`, call `xiu_edit_file` with these arguments to preview a change:

```json
{
  "path": "a.txt",
  "old_string": "hello",
  "new_string": "howdy",
  "dry_run": true
}
```

Inspect the result before omitting `dry_run` to write. Use `tools/list` to discover the other `xiu_` tools and
[the command reference](docs/spec/SPEC-xiu-surface.md#commands) for their inputs.

## Part of Code Chi

Xiu is one of the [Code Chi](https://code-chi.ai) tools for teams of coding agents:

| Tool | Program | What it does |
|---|---|---|
| [Code Chi Ting](https://github.com/codedaptive/ting) | `ccting` | Reads the code and graphs it |
| [Code Chi Tao](https://github.com/codedaptive/tao) | `cctao` | Checks the code for lint against standards |
| [Code Chi Jin](https://github.com/codedaptive/jin) | `ccjin` | Skips tests that already passed on the same inputs, with a receipt for each run |
| [Code Chi Wuji](https://github.com/codedaptive/wuji) | `ccwuji` | Keeps agents apart and lands their work in plain git |
| **Code Chi Xiu** | `ccxiu` | Edits files and refactors code by name |
| [Code Chi Dan](https://github.com/codedaptive/dan) | `ccdan` | Runs a standing team of agents |
| [ccvcslib](https://github.com/codedaptive/ccvcslib) | a library | The git library |

Xiu uses Ting for symbol operations and parse checks. Dan uses Wuji. Xiu also works with
[MOOT](https://github.com/codedaptive/mootx01-ce).

## Contribute

See the [contributing guide](CONTRIBUTING.md), [charter](docs/spec/CHARTER-xiu.md) and
[acceptance criteria](docs/spec/ACCEPT-xiu.md). For security issues, follow the [security policy](SECURITY.md).
