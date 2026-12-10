<img src="docs/assets/xiu-hero.png" alt="Code Chi Xiu: rename, move and edit code across every file at once. One command, every reference updated." width="100%">

<div align="center">

# Xiu

### Change code by name, across every file, without reading them first.

</div>

A coding agent that changes ten lines usually reads the whole file, edits it, often reads it again, and then carries
that file in its context on every later turn. A rename that touches many files multiplies this.

Code Chi Xiu (`ccxiu`, launcher `codechi edit`) is built to take the name of a function or type, or an exact string,
and change only that: edit one symbol, rename, move, inline or delete code across files, and write several changes as
one. Xiu will get each symbol's place from [Code Chi Ting](https://github.com/codedaptive/ting), so the agent will not
need to read a file to find it. The Ting client is built; the commands that use it come next.

> **Gamma: usable today as libraries, moving fast, full beta before Christmas.** The Rust crates in this repository
> work and have tests. The `ccxiu` commands are not wired yet: the binary builds, but it has no commands and prints
> nothing. No release is published yet.

## Why try it

Xiu is built around three promises. What each has today:

- **The agent sends a name and the old and new text, not a file.** The `edits` crate plans one file's string edit and
  the `refactor` crate plans a rename, a delete with cascade and a line removal, each from Ting's answers passed in
  as data. The commands that carry them to a shell or an agent are the next step.
- **A write that carries the hash of the file as the agent last saw it is never applied to a file that changed
  since.** The `edits` crate checks that hash against the file's current hash, which its caller supplies, and answers stale or refused.
- **A write is whole or not at all.** The `files` crate's atomic write either replaces the file or leaves it unchanged,
  and removes its temporary file on failure. After a kill a temporary file may remain, and recovery from it
  (the `.xiu/batches` record) is not built yet.

No speed or token-saving figures are published: nothing measures them yet.

## Get it

No release is published, and the installers refuse to run until one is. `install.sh` and `install.ps1` carry
placeholder signing keys and stop with "this installer carries no release signing key yet ... nothing was installed",
because they never place a download they cannot verify.

Once the first gamma release, `v0.1.0-gamma1`, is out, this is the install. A gamma release is a GitHub pre-release,
so name it. On macOS and Linux (it checks the download against the release's signed `checksums.txt`, needs
`minisign`, installs to `~/.ccxiu/bin` and links `ccxiu` into `~/.local/bin`):

```sh
curl -fsSL https://raw.githubusercontent.com/codedaptive/xiu/main/install.sh | CCXIU_VERSION=v0.1.0-gamma1 sh
```

On Windows (PowerShell), download the script, read it, then run it:

```powershell
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12  # Windows PowerShell 5.1 only
irm https://raw.githubusercontent.com/codedaptive/xiu/main/install.ps1 -OutFile install.ps1
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Version v0.1.0-gamma1
```

To work with the code today, build it from source. You need a Rust toolchain; cargo downloads the dependencies on
the first build.

```sh
git clone -b develop https://github.com/codedaptive/xiu   # development happens on develop
cd xiu
cargo build -p cli     # builds target/debug/ccxiu; its commands are not wired yet
```

## First success

What you can run today is the libraries' own tests:

```sh
cargo test -p files -p edits -p refactor
```

These tests hash and write files, plan string edits and the hash check, and plan renames, deletes and line removals.
A passing run shows the libraries work; it does not show a `ccxiu` command,
because none exists yet. The commands come next.

## When it fails

Only what can go wrong today:

| What you see | Do this |
|---|---|
| `ccxiu: this installer carries no release signing key yet ... nothing was installed.` | Nothing is wrong with your machine. No release is published; build from source as above |
| `ccxiu: minisign is required to verify the release signature and was not found.` (`install.sh`) | Install `minisign` (`brew install minisign`, `apt-get install minisign`, `dnf install minisign`, `pacman -S minisign`) and run it again |
| `cargo: command not found` | Install a Rust toolchain, then open a new terminal |
| `ccxiu` prints nothing and exits 0 | That is the binary today: it has no commands yet |
| `cargo test -p ting` fails | It can fail when Code Chi Ting is not on your `PATH`, because those tests run a real `ccting`. The other crates' tests do not need it |

## Works with MOOT

Code Chi keeps each run honest; [MOOT](https://mootx01.ai) remembers across runs. Xiu is MOOT compatible: an agent
that keeps its memory in MOOT carries what it learned in one session into the next while Xiu makes the edits. Xiu
itself has no MOOT mode.

## Contributing

Open an issue or a pull request on [codedaptive/xiu](https://github.com/codedaptive/xiu). Each crate is a folder under
`crates/` with its own `src/`; `crates/<crate>/INTERFACE.md` lists what each library crate offers. The design is
in `docs/spec/`, and where files disagree, `docs/spec/CHARTER-xiu.md` wins. A spec describes what Xiu will do, not
what it does today: check the code. To report a security problem, see [`SECURITY.md`](SECURITY.md).
