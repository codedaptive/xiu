# files: the zone guide

The files zone: the hash, reading a file's current bytes, atomic writes, line endings and the crate's error type. It
depends on no workspace crate; its external dependencies are sha2 and serde, with serde_json as a dev-dependency.

Every product file in `src/` holds one public symbol. Its pure tests sit in a sibling `<name>_tests.rs`; the tests that
touch the disk sit in `src/integration/`, the lib's `integration::` group.

Atomic writes go through `write_temp`: a temp file in the target's folder, flushed then `sync_all`, then a rename
(`write_atomic`) or a hard link (`create_atomic`). Never write a target in place.

Its public API is in `crates/files/INTERFACE.md`.

## Tests

Unit tests (`ccjin run --level unit crates/files`): the pure tests. The disk tests run with the zone tests.

Zone tests (`tests/` and `src/integration/`): `files-zone`.

Check: `make zone-check DIR=crates/files`.

## Still to come

The `.xiu/batches` record, recovery after a kill, and undo (wo-files-batch).
