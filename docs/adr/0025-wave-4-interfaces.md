# 0025: wave 4: logic takes its disk, Ting and MOOT runner from the program

- Date: 2026-12-22
- Decided by: Designer-Xiu, for test clean-up waves 1 to 4 (milestone xiu 2, plan approved by Bob through creator
  #4746), on the lanes' questions as each part landed. Most spec lines were written by the docs seat as the code
  landed; this ADR records why.

## What changed in the spec
`SPEC-xiu-surface.md`:
- **files.** Every disk operation has an `_on` form that takes a `&dyn Disk`: `write_atomic_within_on`,
  `create_atomic_within_on`, `resolve_path_on`, `check_target_on`, `read_current_at_on`, `check_new_folders_on`,
  `plan_batch_on`, `apply_batch_with_stop_on` and `done_changes_on`. The plain forms call them with `RealDisk`.
  - `Disk` gains `append`; the savings log is written through it. It refuses any Windows reparse point.
  - `DiskEntry` carries `len` for a file.
  - `EntryKind::Other` covers FIFOs, sockets and devices. Xiu never opens one: a read, hash or write is refused
    "is not a regular file", and so is a batch Write, Delete or Move of one, since undo could not put it back. A
    delete outside a batch is allowed.
  - On Windows a link is a name-surrogate reparse point (a symbolic link or a junction).
  - The repository path rules moved from cli into files: `normalise_repo_path`, `plain_path`, `leads_out_reason`,
    `resolve_repo_path_on`, `resolve_repo_parent_on` and `link_text_on`. Their reasons stay strings: they are cli's
    answer texts, byte for byte.
  - The public `apply_batch_within` is removed; `apply_batch_with_stop` replaces it.
- **edits.** edits takes `&dyn ting::Ting`. Its `TingClient` and `LiveTing` are gone. `apply_within_on` takes the
  disk. `join_notes` is public.
- **refactor.** `removed_line_change` is gone: edits' `line_span` gives the same answer for every line
  `symbol_lines` produces. `remove_symbol_lines`' three refusal sentences are given. A stray closing bracket after
  whole attributes above a use is named as its own form.
- **cli.** The binary builds `ting::LiveTing`, `files::RealDisk` and the `MootRunner`, and passes them to `run_main`
  through `Host`. The command logic takes `&dyn ting::Ting`, `&dyn files::Disk` and `&dyn MootRunner`.
  `commit_planned` takes the disk. cli reads files through `files::read_within`, so walls hold on every member of a
  delete cascade, a folder is refused "is a folder" (exit 1, was a disk error) and a link out of the repository is
  refused.

## Why
- House rule 3: logic depends on interfaces, and only the program joins the real disk, Ting and MOOT runner to it.
  Tests then stand in a fake at the interface instead of running the stack.
- House rule 1: each function lives once, in the lowest crate its callers share, so cli's copies of path rules,
  reads and line arithmetic went.
- Never block, never break undo: an entry Xiu cannot read as bytes, or restore, is refused before it is touched.
