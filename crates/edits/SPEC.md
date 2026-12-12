# SPEC: edits

The edits crate is the lane for `edit-file`, `write` and `edit`: one file's change, with the old text found and
checked. The commands themselves are in `docs/spec/SPEC-xiu-surface.md`, section Commands.

The crate depends on `files` and `ting`. It hashes and reads a file through `files` (`files::read_current`), writes through
the atomic writes of `files` in `apply_within`, and talks to Ting only through `TingClient`. `plan_string_edit` and
`plan_symbol_edit` are pure: they do no I/O.

## String edit (`edit-file`)

- `old_string` is found by exact match.
- An empty `old_string` is refused.
- An `old_string` that is not found is refused.
- An `old_string` found more than once is refused unless `replace_all` is set. The refusal gives the count.
- With `replace_all`, every hit is replaced. Hits do not overlap.
- `plan_string_edit` takes the text in one line-ending form and does no line-ending work. `plan_edit_file` puts
  `old_string` and `new_string` in the file's own line ending (`files::detect_eol`, `files::to_eol`) before it matches
  (`docs/spec/SPEC-xiu-surface.md`, section Writing, Line endings).

Every refusal has one plain sentence as its reason. The caller prints it as the answer's `reason`, with exit 1
(`docs/spec/SPEC-xiu-surface.md`, section Exit codes).

## Symbol edit (`edit`)

`plan_symbol_edit` replaces the symbol's span `text[start_byte..end_byte]` with `new_source`. Every byte outside the
span is unchanged.

- `text` is the file's on-disk text. The byte offsets and the 1-based `start_line` are Ting's over it, unconverted: a
  CRLF counts as two bytes. `plan_symbol_edit` takes `old_source` and `new_source` in the file's own line endings and
  does no line-ending work; `plan_edit_symbol` puts them in the file's own line ending first.
- The span must lie inside the text, fall on character boundaries and start on `start_line`, and its text must equal
  `old_source`. Otherwise the plan is refused with a `SymbolRefusal`: `SpanOutsideText`, `SpanMismatch` or
  `OldSourceNotFound`.
- Each `SymbolRefusal` has one plain sentence as its reason. The cli maps `OldSourceNotFound` to exit 1 (refused) and
  the two span refusals to exit 4 (stale: Ting's answer no longer fits the file). The crate returns the refusal.
- `lines_changed` is the lines `new_source` covers in the new text.

## `lines_changed`

`lines_changed` is one `[first, last]` pair over the new file's lines. Lines are 1-based and the pair is inclusive.

- A whole-file `write` is `[1, n]`, or `[]` when the new file is empty.
- An edit that leaves the file empty gives `[]` too.
- With `replace_all`, the pair runs from the first changed line to the last.
- A deletion gives the line it sits on.
- Lines are counted by `\n`, so LF and CRLF both work. A text with CR only counts as one line.

## The hash guard

`check_base_hash` compares the caller's `base_hash` with the file's current hash before a write. A hash is opaque text
here; the crate does not check that it is hex.

| `base_hash` given | The file | Decision | Exit |
|---|---|---|---|
| none | any | proceed | |
| a hash that matches | exists | proceed | |
| a hash that differs | exists | stale | 4 |
| a hash | missing | stale | 4 |
| `absent` | missing | proceed | |
| `absent` | exists | refused | 1 |

Each stale or refused decision carries a one-sentence reason. The exit codes are in `docs/spec/SPEC-xiu-surface.md`,
section Exit codes. The crate returns the decision; the cli picks the exit code.

`absent` is for `write` only. On `edit-file` and `edit` the request fails to read in this crate. The cli maps that to exit 2, an
argument error.

## Requests

`EditFileRequest`, `EditSymbolRequest` and `WriteRequest` each carry `dry_run`, a bool that is false when left out. `replace_all` on
`edit-file` is false when left out. `base_hash` is none when left out.

## Answer field types

- The JSON answer and its field order are the cli's. This crate supplies `FileEntry`, `Outcome` and `LinesChanged`; a file entry's `eol` is files' `Eol`; every key of a file entry is always in the JSON, and `None` is null.
- In a file entry, `old_hash` is null when the file did not exist before the call. `new_hash` is an `Option` too, and
  the type does not force it. `plan_edit_file`, `plan_write` and `plan_edit_symbol` fill it, because the spec puts it
  in every written file's entry.
- `Outcome::Unavailable` is in the enum because the spec has one enum for every verb. `edit-file` and `write` never
  produce it.

## Planning an `edit`

`plan_edit_symbol_within(repo, walls, request, ting)` returns a `PlannedWrite` and writes nothing, or an
`EditSymbolRefusal`. `plan_edit_symbol(repo, request, ting)` does the same with no walls.

- **Ting's answer (A1).** It asks `TingClient::symbol` for `request.symbol`. A found symbol goes on. Any other answer
  is an `EditSymbolRefusal::Answer`:

  | Ting's answer | Outcome | Reason |
  |---|---|---|
  | a name that matches more than one symbol (duplicate ids included) | refused | says how many symbols the name matches; `candidates` lists them in Ting's order, none picked |
  | not found | refused | Ting's message |
  | the index is behind the file | stale | says the file on disk has the hash Ting reports |
  | an answer from another folder's index (`TingError::OutsideRepo`) | refused | the error |
  | any other Ting error | unavailable | the error |

- **A candidate** is `Candidate { id, file, start_line }`: the symbol's id, its file and the line it starts on, so two
  candidates with the same id can be told apart. `candidates` is empty in every other refusal. The crate does not
  render a candidate; the cli does.
- **The file.** Before reading or parse-checking, the symbol's path is resolved against `repo`, then the optional walls,
  following links. A path refusal, including a dangling link, is an `EditSymbolRefusal::Answer` with outcome refused;
  other resolution errors are `Disk`. The resolved file is read with `files::read_current`; a read failure is
  `EditSymbolRefusal::Disk`, with a disk error naming the repository-relative symbol path.
- **The hash checks, in order.** First the caller's `base_hash` against the file's hash (the table in The hash guard;
  `absent` never reaches it). Then, if the file is missing, stale. Then Ting's hash for the symbol against the file's
  hash: a difference is stale. A file that is not UTF-8 text is refused.
- **The splice.** `old_source` and `new_source` are put in the file's own line ending and `plan_symbol_edit` runs on
  Ting's span: a text that differs from `old_source` is refused, a span that no longer fits the file is stale.
- **The parse check (A3)** runs on the new bytes as for `edit-file`. Ting's line and column are passed through in the
  reason: the line is 1-based and the column is counted from 0 in UTF-16 units. A check that was not run puts its note
  in the plan.

## Reading, planning and applying

- `plan_edit_file` and `plan_write` take the bytes `files::read_current` returned and write nothing. The hash guard comes
  first. Then the text is put in the file's own line ending, and the parse check (A3, `docs/spec/SPEC-ting-xiu.md`,
  section Part A) runs on the new bytes. Dry runs get it too, because it sits in the plan.
- `plan_edit_file` refuses a missing file and a file that is not UTF-8 text. `plan_write` over a file that is not UTF-8
  or has no line break writes the content as given. With base_hash `absent` the write must create the file.
- A file that would not parse is refused (exit 1). When the check was not run (Ting does not answer part A, has no
  parser for the file, or gave no answer), the write goes ahead and the plan's note says why.
- `PlannedWrite.old_chars` is the file's character count before the change (UTF-8, each invalid sequence counted as one
  character), 0 when it did not exist. It is the tokens-saved baseline.
- `apply_within(repo, walls, target, plan, ting)` writes the plan whole: with `files::create_atomic_within` when the
  plan creates the file, so anything that appeared since the plan (a file, a folder or a link, dangling included) is not
  replaced and the write fails with `Exists`, unless the link itself lies outside the root or walls (`Refused`); else with
  `files::write_atomic_within`, which writes through a symlink so the link stays a link. These are files' rules: a write
  whose target, or link's target, is outside the repository root or the zone walls, or onto a dangling link, is `Refused`
  with nothing written, as is a folder at the path; a missing parent folder inside the walls is created, one above the
  walls is `Refused`. A failed write is returned and Ting is not told.
- After a good write `apply_within` tells Ting that the file changed (A4, `docs/spec/SPEC-ting-xiu.md`, section Part A). A
  failure to tell Ting never fails the write: the write stands, the outcome is written, `ting_told` is false, and the
  note says why. The caller can then catch Ting up.
- `tell_ting` words the A4 note for one or many paths in one call; an empty list asks Ting nothing and returns no note.

## Not here yet

- The batch record is not in this crate.
