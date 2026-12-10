# SPEC: edits

The edits crate is the lane for `edit-file`, `write` and `edit`: one file's change, with the old text found and
checked. The commands themselves are in `docs/spec/SPEC-xiu-surface.md`, section Commands.

What the crate has today is the planning part, in memory, for `edit-file` and `write`. It does no I/O, no hashing and
no line-ending detection or conversion. Today it depends on `serde` only. The files and ting crates come with the I/O
orders.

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

`absent` is for `write` only. On `edit-file` the request fails to read in this crate. The cli maps that to exit 2, an
argument error.

## Requests

`EditFileRequest` and `WriteRequest` each carry `dry_run`, a bool that is false when left out. `replace_all` on
`edit-file` is false when left out. `base_hash` is none when left out.

## The answer

- The JSON answer has the fields of `docs/spec/SPEC-xiu-surface.md`, section Answer, in that order.
- Every key is always in the JSON. An unset `batch_id`, `reason` or `candidates` is null.
- In a file entry, `old_hash` is null when the file did not exist before the call. `new_hash` is an `Option` too, and
  the crate does not enforce it for written files. The caller fills it, because the spec puts it in every written
  file's entry.
- The crate does not enforce that `reason` is filled on a refusal. The caller does that.
- `Outcome::Unavailable` is in the enum because the spec has one enum for every verb. `edit-file` and `write` never
  produce it.

## Not here yet

- `Eol` is a label for the answer. It is a stand-in here and moves to the files crate.
- Reading files, computing hashes, writing, the batch record and the call to Ting's parse check are not in this crate
  yet.
- The `edit` command (by symbol) has no code here yet.
