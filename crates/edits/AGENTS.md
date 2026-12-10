# edits: the zone guide

The edits crate plans one file's change in memory. It has:
- `plan_string_edit`, for `edit-file`;
- `check_base_hash`, for `edit-file` and `write`;
- the `Answer` types the cli prints.

It does no I/O, no hashing and no line-ending detection or conversion. Those are the files crate's job.

Every product file in `src/` holds one public symbol and has a sibling `<name>_tests.rs`.

The crate's rules are in `crates/edits/SPEC.md`. Its public API is in `crates/edits/INTERFACE.md`.

## Tests

Unit level: `ccjin run --level unit crates/edits`.

There is no zone check yet. `crates/edits/jin.toml` declares `edits-unit` only. The zone integration tests, and the
check that runs them, come with the order that adds the I/O.
