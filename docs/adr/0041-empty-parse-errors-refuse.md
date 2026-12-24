# 0041. An empty parse error list still refuses

- **Date:** 2026-12-24
- **Decided by:** Designer-Xiu, on Coord-ting #8001 and Orc-Xiu #8005 (finding yporrpxq#1).

## What changed in the spec (Edit-file and write)

An A3 answer of `parses: false` with an empty `errors` list is still a parse refusal, with the same exit code. It
names no line and reads `<path> would not parse`.

## Why

ccting 1.1.8 answers a broken Swift file with `parses: false` and no errors, though SPEC-ting-xiu promises a
non-empty list. The spec did not say what Xiu does then. The file does not parse, so the write is refused; there is
no line to name. edits already behaved this way. Tessera is asked to give Swift's errors.
