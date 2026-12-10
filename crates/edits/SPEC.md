# SPEC: edits

The edits crate is the lane for `edit-file`, `write` and `edit`: one file's change, with the old text found and
checked. The commands themselves are in `docs/spec/SPEC-xiu-surface.md`, section Commands.

The crate depends on `files` and `ting`. It hashes through `files`, reads a file with `read_current`, writes through
the atomic writes of `files` in `apply`, and talks to Ting only through `TingClient`. `plan_string_edit` and
`plan_symbol_edit` are pure: they do no I/O.

## String edit (`edit-file`)

- `old_string` is found by exact match.
- An empty `old_string` is refused.
- An `old_string` that is not found is refused.
- An `old_string` found more than once is refused unless `replace_all` is set. The refusal gives the count.
- With `replace_all`, every hit is replaced. Hits do not overlap.
- The text arrives in one line-ending form. Matching across line endings is the caller's job
  (`docs/spec/SPEC-xiu-surface.md`, section Writing, Line endings).

Every refusal has one plain sentence as its reason. The caller prints it as the answer's `reason`, with exit 1
(`docs/spec/SPEC-xiu-surface.md`, section Exit codes).

## Symbol edit (`edit`)

`plan_symbol_edit` replaces the symbol's span `text[start_byte..end_byte]` with `new_source`. Every byte outside the
span is unchanged.

- `text` is the file's on-disk text. The byte offsets and the 1-based `start_line` are Ting's over it, unconverted: a
  CRLF counts as two bytes. `old_source` and `new_source` come in the file's own line endings; the crate does no
  line-ending work.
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

## The answer

- The JSON answer has the fields of `docs/spec/SPEC-xiu-surface.md`, section Answer, in that order.
- Every key is always in the JSON. An unset `batch_id`, `reason` or `candidates` is null.
- In a file entry, `old_hash` is null when the file did not exist before the call. `new_hash` is an `Option` too, and
  the type does not force it. `plan_edit_file` and `plan_write` fill it, because the spec puts it in every written
  file's entry.
- The crate does not enforce that `reason` is filled on a refusal. The caller does that.
- `Outcome::Unavailable` is in the enum because the spec has one enum for every verb. `edit-file` and `write` never
  produce it.

## Reading, planning and applying

- `read_current` returns the file's bytes, or none when it does not exist; any other read failure is a disk error.
- `plan_edit_file` and `plan_write` take the bytes `read_current` returned and write nothing. The hash guard comes
  first. Then the text is put in the file's own line ending, and the parse check (A3, `docs/spec/SPEC-ting-xiu.md`,
  section Part A) runs on the new bytes. Dry runs get it too, because it sits in the plan.
- `plan_edit_file` refuses a missing file and a file that is not UTF-8 text. `plan_write` over a file that is not UTF-8
  or has no line break writes the content as given. With base_hash `absent` the write must create the file.
- A file that would not parse is refused (exit 1). When the check was not run (Ting does not answer part A, has no
  parser for the file, or gave no answer), the write goes ahead and the plan's note says why.
- `PlannedWrite.old_chars` is the file's character count before the change (UTF-8, each invalid sequence counted as one
  character), 0 when it did not exist. It is the tokens-saved baseline.
- `apply` writes the plan whole: with `files::create_atomic` when the plan creates the file, so a file that appeared
  since the plan is not replaced and the write fails with `Exists`; else with `files::write_atomic`. A failed write is
  returned and Ting is not told.
- After a good write `apply` tells Ting that the file changed (A4, `docs/spec/SPEC-ting-xiu.md`, section Part A). A
  failure to tell Ting never fails the write: the write stands, the outcome is written, `ting_told` is false, and the
  note says why. The caller can then catch Ting up.

## Not here yet

- `Eol` is a label for the answer. It is a stand-in here and moves to the files crate.
- The batch record is not in this crate.
- Finding the symbol, the candidates and the parse check come from Ting in part 2; `edit` plans the span splice here.
