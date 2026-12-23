# files: the zone guide

The files zone: the hash, reading a file's current bytes, atomic writes, line endings, the crate's error type, the
zone-walls check, and batches with their record, undo and recovery. It depends on no workspace crate; its external
dependencies are sha2, serde and serde_json.

Every product file in `src/` holds one public symbol. Its pure tests, and its tests on `MemoryDisk` (marked
`// codechi:test zit`), sit in a sibling `<name>_tests.rs`. The tests that touch the real disk sit in `src/integration/`,
the lib's `integration::` group. A few `MemoryDisk` tests already landed in `src/integration/` stay there.

Atomic writes go through `write_temp`: a temp file in the target's folder, flushed then `sync_all`, then a rename
(`write_atomic_within`) or a hard link (`create_atomic_within`). Never write a target in place.

The write and batch surface takes root and walls from the caller: the `_within` forms, and for applying a batch
`apply_batch_with_stop_on(disk, root, walls, canonical, items, stop)`. Its `stop: Option<&dyn StopHook>` is called with
`after_item(done)` after each written item; files reads no env var and never exits, so a caller that wants a kill point
for tests (ccxiu's binary) passes its own hook, and every other caller passes `None`.

Everything that reaches the disk goes through the `Disk` trait (`src/disk/`): `RealDisk` for the program, `MemoryDisk`
for tests. Each public function that touches the disk has an `_on` form taking `disk: &dyn Disk` first. Examples are
`plan_batch_on`, `apply_batch_with_stop_on`, `done_changes_on`, `check_target_on` and `read_current_at_on`. The forms
without `_on` call it with `RealDisk` until their callers switch. `src/repo_path/` holds the repository path rules
cli answers with (their texts are cli's, as `String`).

See [Zone promises: files](../../docs/spec/SPEC-xiu-surface.md#zone-promises-files).

## Tests

Unit tests (`make zone-test-one DIR=crates/files`): the pure tests. The disk tests run with the zone tests.

Zone tests (`tests/` and `src/integration/`): `files-zone`. The batch disk tests are in `src/integration/`;
`tests/support/` serves the `tests/` ZITs.

Check: `make zone-check DIR=crates/files`.

## Batches

`src/record/` holds the record, its JSON and restoring it; `src/batch/` holds apply, undo and recovery; `src/walls/`
holds the walls check.
