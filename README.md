# Code Chi Xiu

Code Chi Xiu (`ccxiu`, launcher `codechi edit`) changes source code by name: it edits one function or type, renames, moves, inlines or deletes code across files, and writes several changes as one, without the agent reading whole files first. The specification is in `docs/spec/`; `docs/spec/CHARTER-xiu.md` wins where any file disagrees.

Status: gamma (v0.1.0-gamma1). Usable today and moving fast; the full beta comes before Christmas.

## Why try it

To change ten lines, an agent usually reads the whole file, edits it, and often reads it again, and that file then stays in its context on every later turn. Xiu takes the symbol's name and its old and new text, and touches nothing else. Every write can carry the hash of the file as the agent last saw it, so a change it has not seen is never overwritten, and every write is whole or not at all.

## Works with MOOT

Code Chi keeps each run honest, [MOOT](https://mootx01.ai) remembers across runs. Xiu is MOOT compatible: an agent that keeps its memory in MOOT carries what it learned in one session into the next while Xiu makes the edits; Xiu itself has no MOOT mode.

## Install

The first gamma release, v0.1.0-gamma1, is not published yet; these commands work once it is. A gamma release is a GitHub pre-release, so name it when you install. On macOS and Linux (the script checks the download against the release's signed `checksums.txt` and needs `minisign`; it installs to `~/.ccxiu/bin`, linked into `~/.local/bin`):

```sh
curl -fsSL https://raw.githubusercontent.com/codedaptive/xiu/main/install.sh | CCXIU_VERSION=v0.1.0-gamma1 sh
```

On Windows (PowerShell), download the script, review it, then run it:

```powershell
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12  # Windows PowerShell 5.1 only
irm https://raw.githubusercontent.com/codedaptive/xiu/main/install.ps1 -OutFile install.ps1
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Version v0.1.0-gamma1
```
