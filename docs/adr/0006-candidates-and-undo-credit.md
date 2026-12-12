# 0006: The shape of an ambiguous name's candidates, and no credit for undo or recovery

- Date: 2026-12-11
- Decided by: Designer-Xiu, while Bob was away, from the spec and the code. It answers Coord-cli #1767 and #983. It
  is on Bob's review list, and he may change it.

## What changed in the spec
- **`SPEC-xiu-surface.md`, "Answer":** a refusal for an ambiguous name lists each candidate as
  `{"id","file","start_line"}`, in Ting's order. The text prints `candidate: <id> (<file>:<start_line>)` for each.
  This holds for every command that takes a symbol, and for batch `edit` items.
- **`SPEC-xiu-surface.md`, "Tokens saved", the estimate:** `undo` credits 0, and so does every file that recovery
  restores.

## Why
- **Candidates.** The spec promised the list (lines 5 and 33) but not its shape, so each lane would have chosen its
  own. edits already returns `Candidate {id, file, start_line}` (`crates/edits/src/candidate.rs`). Ting's ids can
  repeat, so the line is what tells two candidates apart, and Ting's order is kept so that the answer shows what Ting
  answered. The `candidate: ` prefix is the one cli's text answers already use.
- **No credit for undo or recovery.** The baseline is the read the agent did not make before a write it asked for.
  An undo puts back a record, and recovery repairs a killed run; in neither case would the agent have read the file,
  so there is nothing saved to count. This is what cli does today (Coord-cli #983).
