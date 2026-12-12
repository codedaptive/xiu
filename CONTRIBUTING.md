# Contributing to Xiu

Xiu is gamma and moving fast; issues and pull requests are welcome. It is released under the MIT License
([`LICENSE`](LICENSE)).

## Issues

The most useful report is a change Xiu made, or refused, that it should not have. Include:

- the command or MCP tool and its arguments;
- what Xiu answered (`--json` if you can) and what you expected;
- the smallest file that shows it, and its language and line endings (LF or CRLF);
- `ccxiu --version` or the commit you built, `ccting --version`, and your platform.

## Where a fix belongs

| The problem is in | The fix goes to |
|---|---|
| Where a symbol is, what refers to it, or whether a file parses | [Code Chi Ting](https://github.com/codedaptive/ting): Xiu asks Ting and never reads code for itself |
| Everything under `crates/` | Here |

## Build and test

You need a stable Rust toolchain, `git` and `make`:

```sh
git clone -b develop https://github.com/codedaptive/xiu
cd xiu
make check                                  # type-check the whole workspace
cargo test -p <crate>                       # one crate's tests: files, edits, refactor, ting or cli
```

Tests that need Ting run against the installed `ccting` in a throwaway repository they make and remove; without
`ccting` they report "not run".

## How the code is written

- The specification is in `docs/spec/`; `docs/spec/CHARTER-xiu.md` wins where any file disagrees.
- One crate per area under `crates/`; Ting generates the public surface from code. See the zone promises in `docs/spec/SPEC-xiu-surface.md`: [files](docs/spec/SPEC-xiu-surface.md#zone-promises-files), [edits](docs/spec/SPEC-xiu-surface.md#zone-promises-edits), [refactor](docs/spec/SPEC-xiu-surface.md#zone-promises-refactor), [ting](docs/spec/SPEC-xiu-surface.md#zone-promises-ting), [cli](docs/spec/SPEC-xiu-surface.md#zone-promises-cli).
- Small files: one public symbol per file, named after it, at most 150 lines, with its tests in a sibling
  `<name>_tests.rs`.
- `tao.toml` names the code rules `cctao check` applies.
