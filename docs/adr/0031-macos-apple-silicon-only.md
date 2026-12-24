# 0031. macOS is Apple Silicon only

- **Date:** 2026-12-23
- **Decided by:** Bob (via creator #6709; go-ahead for the documents #6763)

## What changed in the spec

- `CHARTER-xiu.md` item 6: "macOS" becomes "macOS (Apple Silicon only)".
- `MISSION-xiu.md` Platforms: "macOS" becomes "macOS on Apple Silicon (arm64)".

Linux and Windows are unchanged. Releases and tags already made are unchanged.

## How the installer behaves

- On an Intel Mac, `install.sh` stops with `Intel Macs are not supported`.
- On an Apple Silicon Mac running under Rosetta (`uname -m` reports `x86_64` and `sysctl hw.optional.arm64` is 1), it installs the arm64 build.

## Why

Bob ruled that Xiu supports macOS on Apple Silicon only, replacing the plan to retry an Intel Mac build. The release workflow and the installer are the orchestrator's; this record covers the product's promise.
