# files: conditions

Each line names a condition a function of the files crate must meet and the test that checks it. Most sections are
public functions; the crate-internal ones are listed too where their tests carry conditions (FilesError::refuse_folder,
link_unsupported, matching_done_record, refuse_other_entry, refuse_target, and the Disk section).

## apply_batch_with_stop_on

- Windows refuses applying a link delete: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_refuses_link_removal` (row: apply delete)
- Applying a link delete leaves files unchanged on Windows: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_refuses_link_removal` (row: apply delete)
- Applying a link delete records no batch on Windows: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_refuses_link_removal` (row: apply delete)
- Windows refuses applying a link move: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_refuses_link_removal` (row: apply move)
- Applying a link move leaves files unchanged on Windows: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_refuses_link_removal` (row: apply move)
- Applying a link move records no batch on Windows: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_refuses_link_removal` (row: apply move)
- One outside write refuses both writes: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: two writes across walls)
- One outside write prevents recording: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: two writes across walls)
- Bookkeeping alone is exempt from walls: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: .xiu outside walls)
- An outward bookkeeping link cannot create records: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: .xiu link outside root)
- A dangling bookkeeping link remains untouched: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: dangling .xiu link)
- An outside done record cannot establish a repeat: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: done record behind .xiu link)
- Write checks target bytes: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: write through link inside root)
- Write replaces target bytes: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: write through link inside root)
- Write retains the link: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: write through link inside root)
- Write refuses an outward target at the named link: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: write through link outside root)
- A destination outside walls leaves the source in place: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: move destination outside walls)
- Write cannot make a parent above walls: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: write folder above walls)
- Move cannot make a destination parent above walls: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: move destination folder above walls)
- Link moves obey the same parent restriction: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: link move destination folder above walls)
- Write refuses a file ancestor: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: write under file)
- Delete refuses a file ancestor: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: delete under file)
- Move refuses a destination under a file: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: move under file)
- A failed later write names the relative path: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_disk_failure_cases`
- A failed later write rolls back earlier bytes: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_disk_failure_cases`
- Successful rollback drops the pending record: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_disk_failure_cases`
- An absolute write path is refused as given: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_path_cases` (row: absolute write)
- A parent escape creates no file: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_path_cases` (row: parent write)
- A parent escape creates no record: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_path_cases` (row: parent write)
- An empty path cannot name a file: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_path_cases` (row: empty write)
- A destination containing a parent component is refused: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_path_cases` (row: parent move)
- An absolute destination leaves the source alone: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_path_cases` (row: absolute move)
- A leading current directory component is accepted: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_path_cases` (row: dot write)
- Even an internal parent component is invalid: `src/record/check_batch_path_tests.rs::check_batch_path_cases` (row: a/../b)
- A final parent component is invalid: `src/record/check_batch_path_tests.rs::check_batch_path_cases` (row: a/..)
- The root itself is invalid: `src/record/check_batch_path_tests.rs::check_batch_path_cases` (row: .)
- An internal current directory component is valid: `src/record/check_batch_path_tests.rs::check_batch_path_cases` (row: sub/./a.txt)
- An ordinary nested relative path is valid: `src/record/check_batch_path_tests.rs::check_batch_path_cases` (row: src/lib.rs)
- An invalid batch path gives RecordPath: `src/record/check_batch_path_tests.rs::check_batch_path_cases` (row: /etc/passwd)
- An invalid batch path gives RecordPath: `src/record/check_batch_path_tests.rs::check_batch_path_cases` (row: ../x)
- An invalid batch path gives RecordPath: `src/record/check_batch_path_tests.rs::check_batch_path_cases` (row: a/../b)
- An invalid batch path gives RecordPath: `src/record/check_batch_path_tests.rs::check_batch_path_cases` (row: a/..)
- An invalid batch path gives RecordPath: `src/record/check_batch_path_tests.rs::check_batch_path_cases` (row: "")
- An invalid batch path gives RecordPath: `src/record/check_batch_path_tests.rs::check_batch_path_cases` (row: .)
- Canonical bytes determine the SHA-256 batch id: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: all ops)
- The pending record preserves item order: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: all ops)
- The pending record preserves the old bytes of existing files: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: all ops)
- Move stores a destination: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: all ops)
- Move stores a null new hash: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: all ops)
- Move reports the moved hash: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: all ops)
- Create stores null old content: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: all ops)
- Create stores a null old hash: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: all ops)
- Delete reports no new hash: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: all ops)
- A matching done record bypasses old hash checks: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: repeat)
- An undone batch is prepared afresh: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: undone, again)
- A destination cannot reuse another item path: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: named twice)
- An absent delete without a hash is Missing: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: delete absent)
- A folder cannot be replaced with bytes: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: write onto a folder)
- An occupied file destination is Exists: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: move onto a file)
- An occupied folder destination sets the folder flag: `src/integration/prepare_batch_tests.rs::prepare_batch_cases` (row: move onto a folder)
- Moving an absent source without a hash gives Missing: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_hash_boundaries` (row: move missing)
- Moving an absent source with a hash gives Stale: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_hash_boundaries` (row: move stale)
- Deleting an absent source with a hash gives Stale: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_hash_boundaries` (row: delete stale)
- Replacing an absent file with a hash gives Stale: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_hash_boundaries` (row: write stale)
- A hashless write requires absence: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_hash_boundaries` (row: create occupied)
- A disk read error through a link names the item, not its target: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: read failure through link)
- An Other entry behind a link is refused as not a regular file, naming the item, not its target: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_refuses_socket_through_link`
- Creation tracks newly made parents for rollback: `src/integration/apply_item_tests.rs::apply_item_cases` (row: create)
- Replacing bytes creates no parents: `src/integration/apply_item_tests.rs::apply_item_cases` (row: replace)
- Moving bytes tracks new destination folders: `src/integration/apply_item_tests.rs::apply_item_cases` (row: move)
- Deletion leaves no source: `src/integration/apply_item_tests.rs::apply_item_cases` (row: delete)
- A competing file at creation is preserved: `src/integration/apply_item_tests.rs::apply_item_cases` (row: create onto a file)
- A move without saved bytes cannot delete its source: `src/integration/apply_item_tests.rs::apply_item_cases` (row: move without bytes)
- Empty bytes encode as an empty string: `src/record/to_hex_tests.rs::to_hex_cases` (row: b"")
- Saved text encodes as lowercase hex: `src/record/to_hex_tests.rs::to_hex_cases` (row: b"old\n")
- Binary bytes preserve leading zeros: `src/record/to_hex_tests.rs::to_hex_cases` (row: &[0x00, 0xab, 0xff])
- Binary bytes encode with lowercase digits: `src/record/to_hex_tests.rs::to_hex_cases` (row: &[0x00, 0xab, 0xff])
- First record creates the ignore-all file: `src/integration/write_record_tests.rs::write_record_cases` (row: no .xiu)
- First record creates id-named JSON: `src/integration/write_record_tests.rs::write_record_cases` (row: no .xiu)
- An existing ignore file is preserved: `src/integration/write_record_tests.rs::write_record_cases` (row: gitignore kept)
- A stale fourth hash reports both hashes: `tests/batch_all_or_nothing.rs::stale_fourth_item_rejects_the_whole_batch` (row: apply)
- A stale fourth hash leaves every file unchanged: `tests/batch_all_or_nothing.rs::stale_fourth_item_rejects_the_whole_batch` (row: apply)
- A repeat returns the same id: `tests/batch_repeat.rs::repeat_done_batch_leaves_files_and_record_unchanged`
- A repeat returns already_done: `tests/batch_repeat.rs::repeat_done_batch_leaves_files_and_record_unchanged`
- A repeat leaves files unchanged: `tests/batch_repeat.rs::repeat_done_batch_leaves_files_and_record_unchanged`
- A repeat leaves the receipt unchanged: `tests/batch_repeat.rs::repeat_done_batch_leaves_files_and_record_unchanged`
- A mixed write, move and delete commits all files: `tests/batch_undo.rs::undo_finished_batch_and_repeat`
- A mixed write, move and delete retains a done receipt: `tests/batch_undo.rs::undo_finished_batch_and_repeat`
- Stopping after item two exits 9: `tests/batch_kill_recovery.rs::killed_batch_is_recovered`
- Stopping after item two leaves exactly two writes: `tests/batch_kill_recovery.rs::killed_batch_is_recovered`
- Stopping after item two leaves a pending receipt: `tests/batch_kill_recovery.rs::killed_batch_is_recovered`
- Disk errors preserve the action: `src/batch/relative_error_tests.rs::relative_error_cases` (row: disk under root)
- Disk errors preserve the cause: `src/batch/relative_error_tests.rs::relative_error_cases` (row: disk under root)
- The root is displayed as a dot: `src/batch/relative_error_tests.rs::relative_error_cases` (row: root itself)
- Occupied file errors preserve file kind: `src/batch/relative_error_tests.rs::relative_error_cases` (row: exists)
- Occupied folder errors preserve folder kind: `src/batch/relative_error_tests.rs::relative_error_cases` (row: exists folder)
- Missing paths lose the root prefix: `src/batch/relative_error_tests.rs::relative_error_cases` (row: missing)
- Stale errors retain both hashes: `src/batch/relative_error_tests.rs::relative_error_cases` (row: stale)
- Refusals retain the reason: `src/batch/relative_error_tests.rs::relative_error_cases` (row: record)
- Refusals retain the relative record name: `src/batch/relative_error_tests.rs::relative_error_cases` (row: record)
- Already relative names remain relative: `src/batch/relative_error_tests.rs::relative_error_cases` (row: already relative)
- Joined absolute names use slash separators: `src/batch/relative_error_tests.rs::relative_error_cases` (row: built from components under root)
- Joined relative names use slash separators: `src/batch/relative_error_tests.rs::relative_error_cases` (row: relative built from components)
- Internal dots are normalized: `src/batch/relative_error_tests.rs::relative_error_cases` (row: relative with a current folder)
- Parent escapes remain visible: `src/batch/relative_error_tests.rs::relative_error_cases` (row: relative that climbs)
- An invalid empty name stays empty: `src/batch/relative_error_tests.rs::relative_error_cases` (row: names no file, empty)
- A bare dot stays visible: `src/batch/relative_error_tests.rs::relative_error_cases` (row: names no file, dot)
- Outside absolute paths are not shortened: `src/batch/relative_error_tests.rs::relative_error_cases` (row: outside root)
- A textual prefix is not a root component: `src/batch/relative_error_tests.rs::relative_error_cases` (row: prefix by string only)
- A refusal keeps its why when made relative: `src/batch/relative_error_tests.rs::relative_error_cases` (row: record)
- A refusal keeps its why when made relative: `src/batch/relative_error_tests.rs::relative_error_cases` (row: already relative)
- A refusal keeps its why when made relative: `src/batch/relative_error_tests.rs::relative_error_cases` (row: relative with a current folder)
- A refusal keeps its why when made relative: `src/batch/relative_error_tests.rs::relative_error_cases` (row: relative that climbs)
- A refusal keeps its why when made relative: `src/batch/relative_error_tests.rs::relative_error_cases` (row: names no file, empty)
- A refusal keeps its why when made relative: `src/batch/relative_error_tests.rs::relative_error_cases` (row: names no file, dot)
- A refusal keeps its why when made relative: `src/batch/relative_error_tests.rs::relative_error_cases` (row: outside root)
- A refusal keeps its why when made relative: `src/batch/relative_error_tests.rs::relative_error_cases` (row: prefix by string only)
- Moving an outward link preserves its text: `src/integration/link_restore_within_tests.rs::link_batch_within_cases` (row: move)
- Moving an outward link preserves target bytes: `src/integration/link_restore_within_tests.rs::link_batch_within_cases` (row: move)
- Deleting an outward link removes only the link: `src/integration/link_restore_within_tests.rs::link_batch_within_cases` (row: delete undo)
- A dangling source is present for deletion: `src/integration/link_restore_within_tests.rs::link_batch_within_cases` (row: dangling delete undo)
- A moved link is recognized without following it: `src/integration/link_restore_within_tests.rs::link_batch_within_cases` (row: move repeat)
- An outward recorded file link refuses a repeat: `src/integration/finished_record_within_tests.rs::apply_batch_with_stop_on_finished_record_leaf_link_cases` (row: link out of the root)
- A dangling recorded file link refuses a repeat: `src/integration/finished_record_within_tests.rs::apply_batch_with_stop_on_finished_record_leaf_link_cases` (row: dangling link)
- An inward link with matching bytes gives the caller’s changes, not the record’s: `src/integration/finished_record_within_tests.rs::apply_batch_with_stop_on_finished_record_leaf_link_cases` (row: link inside the root)
- A repeat cannot hash a target outside walls: `src/integration/finished_record_within_tests.rs::apply_batch_with_stop_on_finished_record_leaf_link_cases` (row: link outside walls)
- Report Exists without the folder flag if a file blocks link publication: `src/integration/create_link_tests.rs::create_link_existing_destination` (row: file)
- Report Exists with the folder flag if a directory blocks link publication: `src/integration/create_link_tests.rs::create_link_existing_destination` (row: folder)
- Roll back newly created folders after a later item fails: `src/integration/roll_back_folders_tests.rs::apply_batch_with_stop_on_removes_folders_after_failed_item`
- Clear the pending record after a later item fails: `src/integration/roll_back_folders_tests.rs::apply_batch_with_stop_on_removes_folders_after_failed_item`
- Move an outward link by link hash: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_outside_link_cases` (row: move with link hash)
- Record the moved link’s text: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_outside_link_cases` (row: move with link hash)
- Do not record external content for a moved link: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_outside_link_cases` (row: move with link hash)
- Do not record the external hash for a moved link: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_outside_link_cases` (row: move with link hash)
- Delete an outward link by link hash: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_outside_link_cases` (row: delete with link hash)
- Do not record external bytes for a deleted link: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_outside_link_cases` (row: delete with link hash)
- Do not record the external hash for a deleted link: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_outside_link_cases` (row: delete with link hash)
- Reject a move using the external file hash as stale: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_outside_link_cases` (row: move with outside hash)
- Leave both locations unchanged after rejecting the external file hash: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_outside_link_cases` (row: move with outside hash)
- Reject deletion using the external file hash as stale: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_outside_link_cases` (row: delete with outside hash)
- Preserve the link after rejecting deletion by external file hash: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_outside_link_cases` (row: delete with outside hash)
- Reject an occupied live-link destination: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_move_onto_live_link`
- Record no move for an occupied live-link destination: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_move_onto_live_link`
- Reject a link hash for an ordinary file even if its bytes equal the link text: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_file_given_link_hash`
- Do not treat a moved link replaced by a plain file as a completed repeat: `src/integration/link_read_within_tests.rs::apply_batch_with_stop_on_moved_link_replaced_by_file`
- A supplied hook receives one StopHook::after_item call per completed item: `src/integration/apply_batch_with_stop_tests.rs::apply_batch_with_stop_cases` (row: hook)
- The done count starts at one and increases by one per call: `src/integration/apply_batch_with_stop_tests.rs::apply_batch_with_stop_cases` (row: hook)
- Each call observes exactly the reported number of writes on disk: `src/integration/apply_batch_with_stop_tests.rs::apply_batch_with_stop_cases` (row: hook)
- A fresh batch with a hook reports already_done as false: `src/integration/apply_batch_with_stop_tests.rs::apply_batch_with_stop_cases` (row: hook)
- Without a hook all items are written: `src/integration/apply_batch_with_stop_tests.rs::apply_batch_with_stop_cases` (row: none)
- A fresh batch without a hook reports already_done as false: `src/integration/apply_batch_with_stop_tests.rs::apply_batch_with_stop_cases` (row: none)
- A completed repeat reports already_done as true: `src/integration/apply_batch_with_stop_tests.rs::apply_batch_with_stop_cases` (row: repeat)
- A completed repeat makes no hook calls: `src/integration/apply_batch_with_stop_tests.rs::apply_batch_with_stop_cases` (row: repeat)
- A completed repeat preserves the written bytes: `src/integration/apply_batch_with_stop_tests.rs::apply_batch_with_stop_cases` (row: repeat)
- A wall refusal gives OutsideWalls: `src/batch/apply_batch_with_stop_on_tests.rs::apply_batch_with_stop_on_cases` (row: refused)

## done_changes_on

- A record that is a symlink is refused at its record path and never followed: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_side_cases` (row: record symlink; unix)
- A removed side returns None: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_side_cases` (row: side removed)
- A folder at a side gives a disk read error at the side path: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_side_cases` (row: folder at side)
- A folder read error has kind IsADirectory on unix: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_side_cases` (row: folder at side; unix)
- A folder at a side under a root reached through a symlink gives a disk read error at the relative side path: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_side_cases` (row: folder at side, linked root; unix)
- A moved link reports the source and destination sides with the link-text hash: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_link_cases` (row: link; unix)
- A moved dangling link reports the source and destination sides with the link-text hash: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_link_cases` (row: dangling link; unix)
- A dangling link's receipt is unchanged when its target appears: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_link_cases` (row: dangling link; unix)
- A completed batch inside walls reports its write: `src/integration/done_changes_on_real_tests.rs::done_changes_on_applied_batch`
- A completed batch inside walls reports both move sides: `src/integration/done_changes_on_real_tests.rs::done_changes_on_applied_batch`
- Changes follow record order: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_cases` (row: finished)
- Move source precedes destination: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_cases` (row: finished)
- Changes include deletes: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_cases` (row: finished)
- An unknown valid id returns None: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_cases` (row: no record)
- A changed destination returns None: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_cases` (row: changed since batch)
- A matching pending record is not a done receipt: `src/integration/done_changes_on_real_tests.rs::done_changes_on_real_cases` (row: pending)
- An outside path outranks an earlier hash mismatch: `src/integration/done_changes_on_real_tests.rs::done_changes_on_refused_cases` (row: outside walls)
- An escaping ancestor outranks an earlier mismatch: `src/integration/done_changes_on_real_tests.rs::done_changes_on_refused_cases` (row: outward folder link)
- A dangling file link outranks an earlier mismatch: `src/integration/done_changes_on_real_tests.rs::done_changes_on_refused_cases` (row: dangling link)
- Recorded links are checked at their own location: `src/integration/link_restore_within_tests.rs::link_batch_within_cases` (row: move repeat)
- A regular side is hashed by its bytes: `src/integration/current_hash_tests.rs::current_hash_cases` (row: file)
- Absence has no hash: `src/integration/current_hash_tests.rs::current_hash_cases` (row: absent)
- A folder gives a disk read error: `src/integration/current_hash_tests.rs::current_hash_cases` (row: a folder)
- A done receipt decodes to its id: `src/integration/read_record_tests.rs::read_record_cases` (row: record)
- A done receipt decodes to its files: `src/integration/read_record_tests.rs::read_record_cases` (row: record)
- A missing receipt is not a disk error: `src/integration/read_record_tests.rs::read_record_cases` (row: no file)
- Malformed JSON is refused at its path: `src/integration/read_record_tests.rs::read_record_cases` (row: bad json)
- A directory in place of a record is a disk read error: `src/integration/read_record_tests.rs::read_record_cases` (row: a folder)
- A wall refusal gives OutsideWalls: `src/batch/done_changes_on_tests.rs::done_changes_on_cases` (row: outside walls)

## matching_done_record (crate-internal)

- A pending record answers None before the side check runs: `src/batch/matching_done_record_tests.rs::matching_done_record_cases` (row: pending)
- The side check's refusal answers: `src/batch/matching_done_record_tests.rs::matching_done_record_cases` (row: check refuses)
- A changed side answers None: `src/batch/matching_done_record_tests.rs::matching_done_record_cases` (row: changed side)
- A done record whose sides match answers the record: `src/batch/matching_done_record_tests.rs::matching_done_record_cases` (row: done matching)
- A wall refusal gives OutsideWalls: `src/batch/matching_done_record_tests.rs::matching_done_record_cases` (row: check refuses)

## plan_batch_on

- Windows refuses planning a link delete: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_refuses_link_removal` (row: plan delete)
- Planning a link delete leaves files unchanged on Windows: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_refuses_link_removal` (row: plan delete)
- Planning a link delete records no batch on Windows: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_refuses_link_removal` (row: plan delete)
- Windows refuses planning a link move: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_refuses_link_removal` (row: plan move)
- Planning a link move leaves files unchanged on Windows: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_refuses_link_removal` (row: plan move)
- Planning a link move records no batch on Windows: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_refuses_link_removal` (row: plan move)
- Planning reports the canonical id: `src/integration/plan_batch_on_real_tests.rs::plan_batch_on_real_cases`
- Planning reports original hashes: `src/integration/plan_batch_on_real_tests.rs::plan_batch_on_real_cases`
- Planning reports replacement hashes: `src/integration/plan_batch_on_real_tests.rs::plan_batch_on_real_cases`
- Planning leaves bytes unchanged: `src/integration/plan_batch_on_real_tests.rs::plan_batch_on_real_cases`
- Planning creates no bookkeeping: `src/integration/plan_batch_on_real_tests.rs::plan_batch_on_real_cases`
- A stale later hash refuses the whole plan: `tests/batch_all_or_nothing.rs::stale_fourth_item_rejects_the_whole_batch` (row: plan)
- Forbidden parent creation has the same path as apply: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: write folder above walls)
- Forbidden parent creation has the same reason as apply: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: write folder above walls)
- Move planning checks new destination folders: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: move destination folder above walls)
- Link move planning checks new folders: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: link move destination folder above walls)
- A write beneath a file is refused: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: write under file)
- A delete beneath a file is refused: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: delete under file)
- A move beneath a file is refused: `src/integration/apply_batch_with_stop_on_real_tests.rs::apply_batch_with_stop_on_real_cases` (row: move under file)
- An absent hashless move is Missing: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_hash_boundaries` (row: move missing)
- Planning an absent hashless move writes nothing: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_hash_boundaries` (row: move missing)
- A missing hashed move is Stale: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_hash_boundaries` (row: move stale)
- A missing hashed delete is Stale: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_hash_boundaries` (row: delete stale)
- A missing hashed write is Stale: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_hash_boundaries` (row: write stale)
- Planning creation requires absence: `src/integration/apply_batch_with_stop_on_real_tests.rs::batch_hash_boundaries` (row: create occupied)
- Repeat plans return the caller’s changes: `src/integration/finished_record_within_tests.rs::apply_batch_with_stop_on_finished_record_leaf_link_cases` (row: link inside the root)
- Repeat plans create no file: `src/integration/finished_record_within_tests.rs::apply_batch_with_stop_on_finished_record_leaf_link_cases` (row: link inside the root)
- A wall refusal gives OutsideWalls: `src/batch/plan_batch_on_tests.rs::plan_batch_on_cases` (row: Some("in"))

## plan_recovery_on

- With no bookkeeping on the given disk the plan is empty: `src/batch/plan_recovery_on_tests.rs::plan_recovery_on_cases`
- A pending write on the given disk is reported as undone: `src/batch/plan_recovery_on_tests.rs::plan_recovery_on_cases`
- Planning recovery leaves the given disk's bytes and record unchanged: `src/batch/plan_recovery_on_tests.rs::plan_recovery_on_cases`
- A pending write is reported as undone: `src/integration/plan_recovery_on_real_tests.rs::plan_recovery_on_real_cases`
- Planning recovery of a pending write leaves bytes unchanged: `src/integration/plan_recovery_on_real_tests.rs::plan_recovery_on_real_cases`
- Planning recovery of a pending write leaves the receipt unchanged: `src/integration/plan_recovery_on_real_tests.rs::plan_recovery_on_real_cases`
- The plan lists earlier recoveries: `src/integration/plan_recovery_on_real_tests.rs::plan_recovery_on_partial_report_cases`
- The plan lists the first stop: `src/integration/plan_recovery_on_real_tests.rs::plan_recovery_on_partial_report_cases`
- Planning leaves both records unchanged: `src/integration/plan_recovery_on_real_tests.rs::plan_recovery_on_partial_report_cases`
- An outside receipt is unchanged: `src/integration/recover_kept_within_tests.rs::plan_recovery_on_kept`
- Outside bytes are unchanged: `src/integration/recover_kept_within_tests.rs::plan_recovery_on_kept`
- The outside record is listed as kept: `src/integration/recover_kept_within_tests.rs::plan_recovery_on_kept`
- Plans include inside sides of kept records: `src/integration/recover_kept_within_tests.rs::plan_recovery_on_kept` (shared row in `check_kept_side_cases`: link delete outside and write inside)
- Plans retain both sides of kept link moves: `src/integration/recover_kept_within_tests.rs::plan_recovery_on_kept` (shared row in `check_kept_side_cases`: link move from outside to inside)
- Planning a move preserves both temps: `src/integration/recover_record_tests.rs::recover_record_cases` (row: dry run)
- Planning a move preserves the receipt: `src/integration/recover_record_tests.rs::recover_record_cases` (row: dry run)

## plan_undo_on

- Planning an undo on the given disk leaves its bytes unchanged: `src/batch/plan_undo_on_tests.rs::plan_undo_on_cases`
- Already restored bytes give an empty already-done plan: `src/batch/plan_undo_on_tests.rs::plan_undo_on_cases`
- A third hash gives Stale naming the relative entry: `src/batch/plan_undo_on_tests.rs::plan_undo_on_cases`
- A wall refusal names the relative entry: `src/batch/plan_undo_on_tests.rs::plan_undo_on_cases`
- A wall refusal gives OutsideWalls: `src/batch/plan_undo_on_tests.rs::plan_undo_on_cases`
- Planning link restoration is refused off Unix: `src/integration/undo_batch_on_real_tests.rs::undo_refuses_link_restoration` (row: plan)
- Planning link restoration off Unix leaves files unchanged: `src/integration/undo_batch_on_real_tests.rs::undo_refuses_link_restoration` (row: plan)
- Planning link restoration off Unix leaves the receipt unchanged: `src/integration/undo_batch_on_real_tests.rs::undo_refuses_link_restoration` (row: plan)
- Already restored bytes give an empty already-done plan: `src/integration/plan_undo_on_real_tests.rs::plan_undo_on_real_cases`
- A third hash gives Stale: `src/integration/plan_undo_on_real_tests.rs::plan_undo_on_real_cases`
- A third hash leaves bytes unchanged: `src/integration/plan_undo_on_real_tests.rs::plan_undo_on_real_cases`
- A wall refusal names the relative entry: `src/integration/plan_undo_on_real_tests.rs::plan_undo_on_real_cases`
- A folder at a side under a root reached through a symlink gives a disk read error at the relative side path: `src/integration/plan_undo_on_real_tests.rs::plan_undo_on_real_folder_at_side_linked_root` (unix)
- The plan lists inverse operations in restoration order: `src/integration/restore_record_tests.rs::restore_record_cases` (row: dry run)
- The plan lists hashes in restoration order: `src/integration/restore_record_tests.rs::restore_record_cases` (row: dry run)
- Planning performs no inverse operations: `src/integration/restore_record_tests.rs::restore_record_cases` (row: dry run)
- A mixed plan names every affected path: `tests/batch_undo.rs::undo_finished_batch_and_repeat`
- A mixed plan leaves the receipt unchanged: `tests/batch_undo.rs::undo_finished_batch_and_repeat`
- A mixed plan leaves files unchanged: `tests/batch_undo.rs::undo_finished_batch_and_repeat`

## recover_on

- A pending write on the given disk is undone and its record removed: `src/batch/recover_on_tests.rs::recover_on_cases` (row: pending)
- A done record on the given disk stays with its bytes: `src/batch/recover_on_tests.rs::recover_on_cases` (row: done)
- A record outside walls is kept with its sides: `src/batch/recover_on_tests.rs::recover_on_cases` (row: pending outside walls)
- A kept record's bytes and record are unchanged: `src/batch/recover_on_tests.rs::recover_on_cases` (row: pending outside walls)
- Recovery restores only written files: `tests/batch_kill_recovery.rs::killed_batch_is_recovered`
- Recovery reports restored files: `tests/batch_kill_recovery.rs::killed_batch_is_recovered`
- Recovery removes the receipt: `tests/batch_kill_recovery.rs::killed_batch_is_recovered`
- Recovery removes temps: `tests/batch_kill_recovery.rs::killed_batch_is_recovered`
- Recovery is repeatable: `tests/batch_kill_recovery.rs::killed_batch_is_recovered`
- No bookkeeping means no recovery: `src/integration/recover_on_real_tests.rs::recover_on_real_cases` (row: no .xiu)
- Done receipts remain intact: `src/integration/recover_on_real_tests.rs::recover_on_real_cases` (row: done record)
- Parent escapes stop recovery: `src/integration/recover_on_real_tests.rs::recover_on_invalid_record_path_cases` (row: parent path)
- Recovery writes nothing on a parent escape: `src/integration/recover_on_real_tests.rs::recover_on_invalid_record_path_cases` (row: parent path)
- Absolute paths stop recovery: `src/integration/recover_on_real_tests.rs::recover_on_invalid_record_path_cases` (row: absolute path)
- Recovery writes nothing on an absolute path: `src/integration/recover_on_real_tests.rs::recover_on_invalid_record_path_cases` (row: absolute path)
- A later stale record stops recovery: `src/integration/recover_on_real_tests.rs::recover_on_partial_report_cases`
- Earlier restorations stand after a later stale record: `src/integration/recover_on_real_tests.rs::recover_on_partial_report_cases`
- Earlier restorations are reported after a later stale record: `src/integration/recover_on_real_tests.rs::recover_on_partial_report_cases`
- A stray write destination prevents restoration: `src/integration/recover_on_real_tests.rs::recover_on_refuses_write_record_naming_a_destination`
- A stray write destination prevents sweeping: `src/integration/recover_on_real_tests.rs::recover_on_refuses_write_record_naming_a_destination`
- An outward file link protects the target: `src/integration/recover_on_real_tests.rs::recover_on_refuses_pending_write_at_leaf_link_out_of_root`
- An outward file link protects the target’s temps: `src/integration/recover_on_real_tests.rs::recover_on_refuses_pending_write_at_leaf_link_out_of_root`
- Recovery writes through an inward file link: `src/integration/recover_on_real_tests.rs::recover_on_restores_link_and_sweeps_target_temp`
- Recovery sweeps beside the target of an inward file link: `src/integration/recover_on_real_tests.rs::recover_on_restores_link_and_sweeps_target_temp`
- An escaping bookkeeping folder stops recovery at the relative batches path: `src/integration/recover_on_real_tests.rs::recover_on_refuses_xiu_link_outside_root`
- A record symlink is refused: `src/integration/recover_on_real_tests.rs::recover_on_refuses_pending_record_link_outside_root`
- Recovery does not follow a record symlink: `src/integration/recover_on_real_tests.rs::recover_on_refuses_pending_record_link_outside_root`
- Recovery does not delete a record symlink: `src/integration/recover_on_real_tests.rs::recover_on_refuses_pending_record_link_outside_root`
- Malformed later JSON prevents any earlier restoration: `src/integration/recover_on_real_tests.rs::recover_on_parses_all_before_restore`
- Off Unix a required link restoration stops all recovery: `src/integration/recover_on_real_tests.rs::recover_on_preflights_unsupported_links`
- Off Unix kept records are collected before the link restoration stop: `src/integration/recover_on_real_tests.rs::recover_on_preflights_unsupported_links`
- Only pending JSON entries participate: `src/integration/pending_records_tests.rs::pending_records_cases` (row: pending only, sorted)
- Pending entries follow filename order: `src/integration/pending_records_tests.rs::pending_records_cases` (row: pending only, sorted)
- Unreadable JSON identifies its record: `src/integration/pending_records_tests.rs::pending_records_cases` (row: unreadable)
- Recovery restores a move: `src/integration/recover_record_tests.rs::recover_record_cases` (row: undone)
- Recovery sweeps both move sides before dropping the receipt: `src/integration/recover_record_tests.rs::recover_record_cases` (row: undone)
- Unexpected destination bytes preserve both move sides: `src/integration/recover_record_tests.rs::recover_record_cases` (row: neither side)
- Unexpected destination bytes preserve temps: `src/integration/recover_record_tests.rs::recover_record_cases` (row: neither side)
- Unexpected destination bytes preserve the receipt: `src/integration/recover_record_tests.rs::recover_record_cases` (row: neither side)
- Only matching dot-prefixed temp names are swept: `src/integration/sweep_temps_tests.rs::sweep_temps_cases` (row: beside a.txt)
- A missing parent needs no sweep: `src/integration/sweep_temps_tests.rs::sweep_temps_cases` (row: missing folder)
- Restoring a deleted link recreates its text: `src/integration/link_restore_within_tests.rs::recover_on_deleted_link`
- Restoring a deleted link leaves outside bytes unchanged: `src/integration/link_restore_within_tests.rs::recover_on_deleted_link`
- A record outside walls is reported: `src/integration/recover_kept_within_tests.rs::recover_on_kept_cases` (row: outside only)
- A record outside walls is retained: `src/integration/recover_kept_within_tests.rs::recover_on_kept_cases` (row: outside only)
- Temps for a record outside walls are retained: `src/integration/recover_kept_within_tests.rs::recover_on_kept_cases` (row: outside only)
- Recovery continues to the next in-wall record: `src/integration/recover_kept_within_tests.rs::recover_on_kept_cases` (row: continues inside)
- Kept records follow filename order: `src/integration/recover_kept_within_tests.rs::recover_on_kept_cases` (row: two kept records)
- Kept paths follow entry order: `src/integration/recover_kept_within_tests.rs::recover_on_kept_cases` (row: two kept records)
- A mixed record retains inside writes and outside link deletes together: `src/integration/recover_kept_within_tests.rs::recover_on_kept_cases` (shared row in `check_kept_side_cases`: link delete outside and write inside)
- Both move sides inherit the link flag: `src/integration/recover_kept_within_tests.rs::recover_on_kept_cases` (shared row in `check_kept_side_cases`: link move from outside to inside)
- An escaping target is refused rather than kept: `src/integration/recover_kept_within_tests.rs::recover_on_root_refusals_before_walls` (row: outside root link)
- An invalid delete is refused rather than kept: `src/integration/recover_kept_within_tests.rs::recover_on_root_refusals_before_walls` (row: unreadable delete)
- Without walls an escaping ancestor is still refused: `src/integration/recover_kept_within_tests.rs::recover_on_refuses_outside_root_without_walls`
- Without walls nothing is kept for an escaping ancestor: `src/integration/recover_kept_within_tests.rs::recover_on_refuses_outside_root_without_walls`
- An in-wall path is not kept: `src/batch/outside_walls_tests.rs::outside_walls_cases` (row: inside)
- An outside delete is listed: `src/batch/outside_walls_tests.rs::outside_walls_cases` (row: outside)
- An outside move destination is listed: `src/batch/outside_walls_tests.rs::outside_walls_cases` (row: destination)
- Multiple outside paths preserve order: `src/batch/outside_walls_tests.rs::outside_walls_cases` (row: ordered)
- Absent walls exclude nothing: `src/batch/outside_walls_tests.rs::outside_walls_cases` (row: no walls)
- Empty walls exclude nothing: `src/batch/outside_walls_tests.rs::outside_walls_cases` (row: empty walls)
- An invalid path prevents keeping any part: `src/batch/outside_walls_tests.rs::outside_walls_cases` (row: invalid absolute)
- A malformed delete is not eligible for keeping: `src/batch/outside_walls_tests.rs::outside_walls_cases` (row: delete with destination)
- Regular deletes have one non-link side: `src/batch/kept_sides_tests.rs::kept_sides_cases` (row: delete)
- Regular moves have separate non-link source and destination sides: `src/batch/kept_sides_tests.rs::kept_sides_cases` (row: move)
- Mixed operations retain every side in entry order: `src/batch/kept_sides_tests.rs::kept_sides_cases` (row: mixed record in order)

## undo_batch_on

- An unknown id is refused naming the relative record path: `src/batch/undo_batch_on_tests.rs::undo_batch_on_cases`
- A wall refusal leaves the given disk's bytes and record unchanged: `src/batch/undo_batch_on_tests.rs::undo_batch_on_cases`
- Undo restores the old bytes on the given disk: `src/batch/undo_batch_on_tests.rs::undo_batch_on_cases`
- Undo reports the change with reversed hashes: `src/batch/undo_batch_on_tests.rs::undo_batch_on_cases`
- A wall refusal gives OutsideWalls: `src/batch/undo_batch_on_tests.rs::undo_batch_on_cases`
- An unknown id gives Record: `src/batch/undo_batch_on_tests.rs::undo_batch_on_cases`
- Off Unix a required link restoration refuses the whole undo: `src/integration/undo_batch_on_real_tests.rs::undo_refuses_link_restoration` (row: undo)
- Off Unix undo writes nothing when link restoration is required: `src/integration/undo_batch_on_real_tests.rs::undo_refuses_link_restoration` (row: undo)
- Undo restores original write bytes: `tests/batch_undo.rs::undo_finished_batch_and_repeat`
- Undo restores original move bytes: `tests/batch_undo.rs::undo_finished_batch_and_repeat`
- Undo restores original delete bytes: `tests/batch_undo.rs::undo_finished_batch_and_repeat`
- Undo removes the move destination: `tests/batch_undo.rs::undo_finished_batch_and_repeat`
- A second undo has no changes: `tests/batch_undo.rs::undo_finished_batch_and_repeat`
- A second undo preserves the receipt: `tests/batch_undo.rs::undo_finished_batch_and_repeat`
- A later stale side preserves earlier files: `src/integration/undo_batch_on_real_tests.rs::undo_batch_on_real_cases`
- A later stale side preserves the receipt: `src/integration/undo_batch_on_real_tests.rs::undo_batch_on_real_cases`
- A later stale side reports both hashes: `src/integration/undo_batch_on_real_tests.rs::undo_batch_on_real_cases`
- A recorded parent escape leaves the record unchanged: `src/integration/undo_batch_on_real_tests.rs::undo_batch_on_invalid_record_path_cases` (row: parent path)
- An absolute move destination cannot be restored: `src/integration/undo_batch_on_real_tests.rs::undo_batch_on_invalid_record_path_cases` (row: absolute destination)
- An unknown id names the relative JSON path: `src/integration/undo_batch_on_real_tests.rs::undo_batch_on_unknown_id_path`
- An outward bookkeeping link cannot supply a done record: `src/integration/undo_batch_on_real_tests.rs::undo_batch_on_refuses_done_record_behind_xiu_link`
- A done receipt is eligible for restoration: `src/integration/done_record_tests.rs::done_record_cases` (row: done)
- Uppercase ids are refused: `src/integration/done_record_tests.rs::done_record_cases` (row: upper-case id)
- An id cannot select another folder: `src/integration/done_record_tests.rs::done_record_cases` (row: path in id)
- Missing receipts are refused: `src/integration/done_record_tests.rs::done_record_cases` (row: no record)
- A pending receipt is not undoable: `src/integration/done_record_tests.rs::done_record_cases` (row: pending)
- Exactly 64 lowercase hex digits select the local JSON record: `src/record/record_path_tests.rs::record_path_cases` (row: well formed)
- 63 digits are invalid: `src/record/record_path_tests.rs::record_path_cases` (row: too short)
- 65 digits are invalid: `src/record/record_path_tests.rs::record_path_cases` (row: too long)
- A lowercase non-hex character is invalid: `src/record/record_path_tests.rs::record_path_cases` (row: non-hex)
- An empty id is invalid: `src/record/record_path_tests.rs::record_path_cases` (row: empty)
- An invalid batch id gives Record: `src/record/record_path_tests.rs::record_path_cases` (row: uppercase)
- An invalid batch id gives Record: `src/record/record_path_tests.rs::record_path_cases` (row: too short)
- An invalid batch id gives Record: `src/record/record_path_tests.rs::record_path_cases` (row: too long)
- An invalid batch id gives Record: `src/record/record_path_tests.rs::record_path_cases` (row: non-hex)
- An invalid batch id gives Record: `src/record/record_path_tests.rs::record_path_cases` (row: path trick)
- An invalid batch id gives Record: `src/record/record_path_tests.rs::record_path_cases` (row: empty)
- Empty content decodes to zero bytes: `src/record/from_hex_tests.rs::from_hex_cases` (row: "")
- Saved text decodes with its newline: `src/record/from_hex_tests.rs::from_hex_cases` (row: 6f6c640a)
- Binary content preserves zero bytes: `src/record/from_hex_tests.rs::from_hex_cases` (row: 00abff)
- Binary content preserves high bytes: `src/record/from_hex_tests.rs::from_hex_cases` (row: 00abff)
- Odd digit counts are invalid: `src/record/from_hex_tests.rs::from_hex_cases` (row: abc)
- Uppercase hex is invalid: `src/record/from_hex_tests.rs::from_hex_cases` (row: AB)
- Non-hex content is invalid: `src/record/from_hex_tests.rs::from_hex_cases` (row: zz)
- Every possible byte survives a record round trip: `src/record/from_hex_tests.rs::from_hex_cases`
- Deleting a link records its text for restoration: `src/record/record_sides_tests.rs::record_sides_cases` (row: delete link)
- Both move sides use link hashes: `src/record/record_sides_tests.rs::record_sides_cases` (row: move link)
- Only the move source restores text: `src/record/record_sides_tests.rs::record_sides_cases` (row: move link)
- A write carrying link text is unreadable: `src/record/record_sides_tests.rs::record_sides_cases` (row: write link)
- Link text and saved bytes are mutually exclusive: `src/record/record_sides_tests.rs::record_sides_cases` (row: link with content)
- Empty link text is unreadable: `src/record/record_sides_tests.rs::record_sides_cases` (row: empty link)
- Ordinary operations expand to ordered restoration sides: `src/record/record_sides_tests.rs::record_sides_cases` (row: write, create, delete, move)
- Restoration sides contain decoded bytes: `src/record/record_sides_tests.rs::record_sides_cases` (row: write, create, delete, move)
- Invalid content names its entry: `src/record/record_sides_tests.rs::record_sides_cases` (row: bad hex)
- A move needs a destination: `src/record/record_sides_tests.rs::record_sides_cases` (row: move with no destination)
- Recorded writes must stay inside the repository: `src/record/record_sides_tests.rs::record_sides_cases` (row: write outside the repository)
- Move destinations must be relative: `src/record/record_sides_tests.rs::record_sides_cases` (row: move to an absolute destination)
- Invalid destination paths precede operation checks: `src/record/record_sides_tests.rs::record_sides_cases` (row: write naming an absolute destination)
- A write cannot have a destination: `src/record/record_sides_tests.rs::record_sides_cases` (row: write naming a destination)
- A delete cannot have a destination: `src/record/record_sides_tests.rs::record_sides_cases` (row: delete naming a destination)
- Malformed record contents give Record: `src/record/record_sides_tests.rs::record_sides_cases` (row: write link)
- Malformed record contents give Record: `src/record/record_sides_tests.rs::record_sides_cases` (row: link with content)
- Malformed record contents give Record: `src/record/record_sides_tests.rs::record_sides_cases` (row: empty link)
- Malformed record contents give Record: `src/record/record_sides_tests.rs::record_sides_cases` (row: bad hex)
- Malformed record contents give Record: `src/record/record_sides_tests.rs::record_sides_cases` (row: move with no destination)
- Malformed record contents give Record: `src/record/record_sides_tests.rs::record_sides_cases` (row: write naming a destination)
- Malformed record contents give Record: `src/record/record_sides_tests.rs::record_sides_cases` (row: delete naming a destination)
- An invalid recorded path gives RecordPath: `src/record/record_sides_tests.rs::record_sides_cases` (row: write outside the repository)
- An invalid recorded path gives RecordPath: `src/record/record_sides_tests.rs::record_sides_cases` (row: move to an absolute destination)
- An invalid recorded path gives RecordPath: `src/record/record_sides_tests.rs::record_sides_cases` (row: write naming an absolute destination)
- Links are restored before removals: `src/record/undo_steps_tests.rs::undo_steps_cases` (row: link restored before delete)
- Restore writes precede deletes: `src/record/undo_steps_tests.rs::undo_steps_cases` (row: all at new: writes back first, unchanged u dropped)
- Identical hashes need no change: `src/record/undo_steps_tests.rs::undo_steps_cases` (row: all at new: writes back first, unchanged u dropped)
- Already restored sides require no steps: `src/record/undo_steps_tests.rs::undo_steps_cases` (row: all at old: nothing to do)
- Only unfinished sides are scheduled: `src/record/undo_steps_tests.rs::undo_steps_cases` (row: half restored)
- A third hash is stale against the recorded new hash: `src/record/undo_steps_tests.rs::undo_steps_cases` (row: w changed since)
- Undo reports reversed hashes: `src/integration/restore_record_tests.rs::restore_record_cases` (row: restore)
- Undo deletes created files after restoring bytes: `src/integration/restore_record_tests.rs::restore_record_cases` (row: restore)
- Restored files are left untouched: `src/integration/restore_record_tests.rs::restore_record_cases` (row: repeat)
- A stale first file leaves all operation types unchanged: `src/integration/restore_record_tests.rs::restore_record_cases` (row: w.txt changed since)
- An illegal new parent blocks the whole undo: `src/integration/restore_record_within_tests.rs::restore_record_preflights_every_side` (row: folder above walls)
- A file ancestor blocks the whole undo: `src/integration/restore_record_within_tests.rs::restore_record_preflights_every_side` (row: parent is a file)
- An outward file link is refused: `src/integration/restore_record_within_tests.rs::undo_batch_on_restore_record_leaf_link_cases` (row: link out of the root)
- A dangling file link is refused: `src/integration/restore_record_within_tests.rs::undo_batch_on_restore_record_leaf_link_cases` (row: dangling link)
- Removing a created side removes the link: `src/integration/restore_record_within_tests.rs::undo_batch_on_restore_record_leaf_link_cases` (row: link inside the root)
- Removing a created side preserves the link target: `src/integration/restore_record_within_tests.rs::undo_batch_on_restore_record_leaf_link_cases` (row: link inside the root)
- Restoring bytes recreates missing folders: `src/integration/restore_side_tests.rs::restore_side_cases` (row: write back into a gone folder)
- Undo recreates an outward link with its original text: `src/integration/link_restore_within_tests.rs::link_batch_within_cases` (row: delete undo)
- Undo recreates a dangling link: `src/integration/link_restore_within_tests.rs::link_batch_within_cases` (row: dangling delete undo)
- Undo restores the source link: `src/integration/link_restore_within_tests.rs::link_batch_within_cases` (row: move undo)
- Undo removes the destination: `src/integration/link_restore_within_tests.rs::link_batch_within_cases` (row: move undo)
- Refuse stale undo if a file with matching text replaced a deleted link: `src/integration/link_read_within_tests.rs::undo_batch_on_link_replaced_by_file`

## Kept::new

- A borrowed id and paths produce empty sides: `src/batch/kept_new_tests.rs::kept_new` (row: str)
- An owned id and paths produce empty sides: `src/batch/kept_new_tests.rs::kept_new` (row: string)

## Kept::with_sides

- A borrowed id preserves supplied paths: `src/batch/kept_with_sides_tests.rs::kept_with_sides` (row: str)
- A borrowed id preserves supplied sides: `src/batch/kept_with_sides_tests.rs::kept_with_sides` (row: str)
- An owned id preserves supplied paths: `src/batch/kept_with_sides_tests.rs::kept_with_sides` (row: string)
- An owned id preserves supplied sides: `src/batch/kept_with_sides_tests.rs::kept_with_sides` (row: string)

## KeptOp

- Delete serializes as delete: `src/batch/kept_op_tests.rs::kept_op_cases` (row: Delete)
- MoveSource serializes as move_source: `src/batch/kept_op_tests.rs::kept_op_cases` (row: MoveSource)
- MoveDestination serializes as move_destination: `src/batch/kept_op_tests.rs::kept_op_cases` (row: MoveDestination)
- Write serializes as write: `src/batch/kept_op_tests.rs::kept_op_cases` (row: Write)

## Recovered

- JSON includes the batch id: `src/batch/recovered_tests.rs::recovered_json`
- JSON includes the undone action: `src/batch/recovered_tests.rs::recovered_json`
- JSON includes ordered file paths: `src/batch/recovered_tests.rs::recovered_json`

## RecoveryAction

- The undone token decodes to Undone: `src/batch/recovery_action_tests.rs::recovery_action_json`

## RecoveryReport::new

- Recovered entries are preserved: `src/batch/recovery_report_new_tests.rs::recovery_report_new`
- Kept entries are preserved: `src/batch/recovery_report_new_tests.rs::recovery_report_new`
- The stop error is preserved: `src/batch/recovery_report_new_tests.rs::recovery_report_new`

## detect_eol

- First CRLF wins over later LF: `src/eol/detect_eol_tests.rs::detect_eol_first_break` (row: crlf first)
- First LF wins over later CRLF: `src/eol/detect_eol_tests.rs::detect_eol_first_break` (row: lf first)
- A lone CR before LF text does not select CRLF: `src/eol/detect_eol_tests.rs::detect_eol_first_break` (row: lone cr is no break)
- Without a line break the default is LF: `src/eol/detect_eol_tests.rs::detect_eol_first_break` (row: no break)
- Empty input defaults to LF: `src/eol/detect_eol_tests.rs::detect_eol_first_break` (row: empty)
- A break at byte zero selects LF: `src/eol/detect_eol_tests.rs::detect_eol_first_break` (row: initial lf)
- An empty first line ending in CRLF selects CRLF: `src/eol/detect_eol_tests.rs::detect_eol_first_break` (row: initial crlf)

## to_eol

- Convert every mixed break to LF: `src/eol/to_eol_tests.rs::to_eol_converts_every_ending` (row: mixed to lf)
- Conversion to LF adds no final break: `src/eol/to_eol_tests.rs::to_eol_converts_every_ending` (row: mixed to lf)
- Repeating conversion to LF is stable: `src/eol/to_eol_tests.rs::to_eol_converts_every_ending` (row: mixed to lf)
- Convert every mixed break to CRLF: `src/eol/to_eol_tests.rs::to_eol_converts_every_ending` (row: mixed to crlf)
- Repeating conversion to CRLF does not double CR: `src/eol/to_eol_tests.rs::to_eol_converts_every_ending` (row: mixed to crlf)
- Keep embedded lone CR when converting to LF: `src/eol/to_eol_tests.rs::to_eol_converts_every_ending` (row: lone cr to lf)
- Preserve lone CR even immediately before CRLF when targeting CRLF: `src/eol/to_eol_tests.rs::to_eol_converts_every_ending` (row: lone cr to crlf)
- Keep a final lone CR: `src/eol/to_eol_tests.rs::to_eol_converts_every_ending` (row: trailing cr)
- Leave unbroken text unchanged: `src/eol/to_eol_tests.rs::to_eol_converts_every_ending` (row: no break)
- Leave empty text empty: `src/eol/to_eol_tests.rs::to_eol_converts_every_ending` (row: empty)

## Eol::as_str

- Lf returns `lf`: `src/eol/as_str_tests.rs::eol_as_str` (row: lf)
- Crlf returns `crlf`: `src/eol/as_str_tests.rs::eol_as_str` (row: crlf)

## Eol

- Lf serialises as `"lf"`: `src/eol/eol_tests.rs::eol_json_round_trip` (row: lf)
- `"lf"` deserialises as Lf: `src/eol/eol_tests.rs::eol_json_round_trip` (row: lf)
- Crlf serialises as `"crlf"`: `src/eol/eol_tests.rs::eol_json_round_trip` (row: crlf)
- `"crlf"` deserialises as Crlf: `src/eol/eol_tests.rs::eol_json_round_trip` (row: crlf)

## FilesError::exists

- Preserve a string path in Exists with folder false: `src/error/files_error_exists_tests.rs::files_error_exists` (row: str)
- Preserve a borrowed path in Exists with folder false: `src/error/files_error_exists_tests.rs::files_error_exists` (row: path)
- Preserve an owned path in Exists with folder false: `src/error/files_error_exists_tests.rs::files_error_exists` (row: pathbuf)

## FilesError::exists_folder

- Preserve a string path in Exists with folder true: `src/error/files_error_exists_folder_tests.rs::files_error_exists_folder` (row: str)
- Preserve a borrowed path in Exists with folder true: `src/error/files_error_exists_folder_tests.rs::files_error_exists_folder` (row: path)
- Preserve an owned path in Exists with folder true: `src/error/files_error_exists_folder_tests.rs::files_error_exists_folder` (row: pathbuf)

## FilesError::refused

- Preserve the path in Refused for a borrowed reason: `src/error/files_error_refused_tests.rs::files_error_refused` (row: str)
- Preserve the borrowed reason in Refused: `src/error/files_error_refused_tests.rs::files_error_refused` (row: str)
- Preserve the path in Refused for an owned reason: `src/error/files_error_refused_tests.rs::files_error_refused` (row: string)
- Preserve the owned reason in Refused: `src/error/files_error_refused_tests.rs::files_error_refused` (row: string)
- A refusal without an explicit why gives Other: `src/error/files_error_refused_tests.rs::files_error_refused` (row: default)

## FilesError::refused_as

- Preserve the supplied path, reason and why Link: `src/error/files_error_refused_as_tests.rs::files_error_refused_as` (row: a/link)
- Preserve the supplied path, reason and why Record: `src/error/files_error_refused_as_tests.rs::files_error_refused_as` (row: b/record)

## FilesError::refuse_folder

- A folder is Refused as is a folder: `src/error/files_error_refuse_folder_tests.rs::files_error_refuse_folder` (row: folder)
- A file passes: `src/error/files_error_refuse_folder_tests.rs::files_error_refuse_folder` (row: file)
- Nothing there passes: `src/error/files_error_refuse_folder_tests.rs::files_error_refuse_folder` (row: nothing)
- A folder refusal gives Other: `src/error/files_error_refuse_folder_tests.rs::files_error_refuse_folder` (row: folder)

## FilesError::is_outside_root

- OutsideRoot is true even without the root phrase in the reason: `src/error/files_error_is_outside_root_tests.rs::files_error_is_outside_root` (row: outside root)
- OutsideWalls is false: `src/error/files_error_is_outside_root_tests.rs::files_error_is_outside_root` (row: outside walls)
- Exists is false: `src/error/files_error_is_outside_root_tests.rs::files_error_is_outside_root` (row: exists)
- Missing is false: `src/error/files_error_is_outside_root_tests.rs::files_error_is_outside_root` (row: missing)
- Disk is false: `src/error/files_error_is_outside_root_tests.rs::files_error_is_outside_root` (row: disk)
- Stale is false: `src/error/files_error_is_outside_root_tests.rs::files_error_is_outside_root` (row: stale)
- Other is false even when the reason starts with the outside-root prefix: `src/error/files_error_is_outside_root_tests.rs::files_error_is_outside_root` (row: other with root text)
- Outside-root reasons use forward slashes for relative names: `src/error/slash_path_tests.rs::slash_path_cases` (row: file in a folder)
- Preserve leading dots in record path components: `src/error/slash_path_tests.rs::slash_path_cases` (row: batch record)
- An empty relative remainder displays as dot: `src/error/slash_path_tests.rs::slash_path_cases` (row: empty)
- A dot alone displays as dot: `src/error/slash_path_tests.rs::slash_path_cases` (row: current folder)
- Drop internal dot components: `src/error/slash_path_tests.rs::slash_path_cases` (row: current folder inside)
- Preserve a climbing path as supplied: `src/error/slash_path_tests.rs::slash_path_cases` (row: climbing)
- Preserve an absolute path as supplied: `src/error/slash_path_tests.rs::slash_path_cases` (row: absolute)

## FilesError::Display

- Include the action: `src/error/files_error_tests.rs::files_error_display` (row: disk)
- Include the path: `src/error/files_error_tests.rs::files_error_display` (row: disk)
- Include the underlying error: `src/error/files_error_tests.rs::files_error_display` (row: disk)
- Name the missing path: `src/error/files_error_tests.rs::files_error_display` (row: missing)
- Show expected then found hashes for a changed file: `src/error/files_error_tests.rs::files_error_display` (row: stale, both hashes)
- Show absent in the expected position for an unexpected file: `src/error/files_error_tests.rs::files_error_display` (row: stale, expected absent)
- Show absent in the found position for a vanished file: `src/error/files_error_tests.rs::files_error_display` (row: stale, found absent)
- Report an existing non-folder without a folder suffix: `src/error/files_error_exists_tests.rs::files_error_exists` (row: str)
- Report an existing folder explicitly: `src/error/files_error_exists_folder_tests.rs::files_error_exists_folder` (row: str)
- Display the supplied path followed by the refusal reason: `src/error/files_error_refused_tests.rs::files_error_refused` (row: string)

## FilesError::source

- Disk exposes the underlying I/O error: `src/error/files_error_source_tests.rs::files_error_source` (row: disk)
- Exists has no source: `src/error/files_error_source_tests.rs::files_error_source` (row: exists)
- Missing has no source: `src/error/files_error_source_tests.rs::files_error_source` (row: missing)
- Stale has no source: `src/error/files_error_source_tests.rs::files_error_source` (row: stale)
- Refused has no source: `src/error/files_error_source_tests.rs::files_error_source` (row: refused)

## RefusedWhy

- The value set is exactly OutsideRoot, OutsideWalls, Link, NotRegularFile, RecordPath, Record, OffUnix and Other: `src/error/refused_why_tests.rs::refused_why_values`
- OutsideRoot debug-names as OutsideRoot, copies, and equals itself and no other value: `src/error/refused_why_tests.rs::refused_why_values` (row: outside root)
- OutsideWalls debug-names as OutsideWalls, copies, and equals itself and no other value: `src/error/refused_why_tests.rs::refused_why_values` (row: outside walls)
- Link debug-names as Link, copies, and equals itself and no other value: `src/error/refused_why_tests.rs::refused_why_values` (row: link)
- NotRegularFile debug-names as NotRegularFile, copies, and equals itself and no other value: `src/error/refused_why_tests.rs::refused_why_values` (row: not regular file)
- RecordPath debug-names as RecordPath, copies, and equals itself and no other value: `src/error/refused_why_tests.rs::refused_why_values` (row: record path)
- Record debug-names as Record, copies, and equals itself and no other value: `src/error/refused_why_tests.rs::refused_why_values` (row: record)
- OffUnix debug-names as OffUnix, copies, and equals itself and no other value: `src/error/refused_why_tests.rs::refused_why_values` (row: off unix)
- Other debug-names as Other, copies, and equals itself and no other value: `src/error/refused_why_tests.rs::refused_why_values` (row: other)

## hash_bytes

- Empty bytes have the published SHA-256 digest: `src/hash/hash_bytes_tests.rs::hash_bytes_known_values` (row: empty)
- Return the 64 lowercase hexadecimal SHA-256 characters for text: `src/hash/hash_bytes_tests.rs::hash_bytes_known_values` (row: abc)
- Hash every byte value unchanged across multiple blocks: `src/hash/hash_bytes_tests.rs::hash_bytes_known_values` (row: binary)

## hash_file

- An empty file has the empty digest, not Missing: `src/integration/hash_file_tests.rs::hash_file_outcomes` (row: empty)
- Hash current file bytes without a prefix: `src/integration/hash_file_tests.rs::hash_file_outcomes` (row: abc)
- An absent path gives Missing naming that path: `src/integration/hash_file_tests.rs::hash_file_outcomes` (row: missing)
- A non-missing failure gives Disk naming the path: `src/integration/hash_file_tests.rs::hash_file_outcomes` (row: folder)
- A non-missing failure gives Disk with action read: `src/integration/hash_file_tests.rs::hash_file_outcomes` (row: folder)
- A file containing `link:abc` has the same digest as a link hash for `abc`: `src/integration/hash_file_tests.rs::hash_file_outcomes` (row: prefix)
- Follow a file link and hash the target contents: `src/integration/hash_file_tests.rs::hash_file_outcomes` (row: link)
- A dangling link gives Missing naming the link: `src/integration/hash_file_tests.rs::hash_file_outcomes` (row: dangling)
- The underlying unrooted read returns the raw bytes at an absolute path: `src/integration/read_current_tests.rs::read_current_outcomes` (row: non-empty)
- The unrooted read distinguishes present empty bytes from absence: `src/integration/read_current_tests.rs::read_current_outcomes` (row: empty)
- The unrooted read supplies None for conversion to Missing: `src/integration/read_current_tests.rs::read_current_outcomes` (row: missing)
- The unrooted read propagates Disk with the supplied absolute path: `src/integration/read_current_tests.rs::read_current_outcomes` (row: folder)
- The unrooted read propagates Disk with action read: `src/integration/read_current_tests.rs::read_current_outcomes` (row: folder)

## link_hash

- Hash `link:` followed by the literal target bytes: `src/hash/link_hash_tests.rs::link_hash_cases` (row: abc)
- Empty target text hashes the prefix alone: `src/hash/link_hash_tests.rs::link_hash_cases` (row: "")
- Unix non-UTF-8 target bytes are not rewritten: `src/hash/link_hash_tests.rs::link_hash_cases` (row: raw unix)
- Unix parent steps are not rewritten: `src/hash/link_hash_tests.rs::link_hash_cases` (row: raw unix)

## read_current_at

- Read current bytes relative to the supplied root: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: non-empty)
- An empty file gives present empty bytes: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: empty)
- An absent file gives None: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: missing)
- Reading a folder gives Disk with action read: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: folder)
- Reading a folder names only the supplied relative path: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: folder)
- Refuse even an absolute path under the root: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: absolute)
- Refuse an internal parent step even if it reaches a file inside the root: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: parent part)
- Refuse an empty path: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: empty path)
- Refuse dot naming the root: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: root itself)
- Refuse a parent step returning to the root: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: root by climbing back)
- An invalid read path gives Other: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: absolute)
- An invalid read path gives Other: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: parent part)
- An invalid read path gives Other: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: empty path)
- An invalid read path gives Other: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: root itself)
- An invalid read path gives Other: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: root by climbing back)
- A missing intermediate folder gives None: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: missing parent)
- Follow a file link when reading: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: link)
- A link with no target gives None: `src/integration/read_current_at_tests.rs::read_current_at_outcomes` (row: dangling)
- Classify a successful read as Some with the original bytes: `src/read/classify_tests.rs::classify_outcomes` (row: bytes)
- Classify NotFound as None rather than a disk error: `src/read/classify_tests.rs::classify_outcomes` (row: missing)
- Permission denial propagates the original I/O error as Disk: `src/read/classify_tests.rs::classify_outcomes` (row: denied)
- Permission denial reports action read: `src/read/classify_tests.rs::classify_outcomes` (row: denied)
- Permission denial reports the supplied path: `src/read/classify_tests.rs::classify_outcomes` (row: denied)
- A file whose followed metadata is Other is refused as not a regular file, naming the supplied relative path: `src/disk/memory_disk_other_at_read_tests.rs::other_at_read_rows` (row: read refused)
- Followed metadata of kind Other gives NotRegularFile on read: `src/disk/memory_disk_other_at_read_tests.rs::other_at_read_rows` (row: read refused)

## read_current_at_on

- An invalid read path gives Other: `src/read/read_current_at_on_tests.rs::read_current_at_on_cases` (row: absolute)
- An invalid read path gives Other: `src/read/read_current_at_on_tests.rs::read_current_at_on_cases` (row: parent part)
- An invalid read path gives Other: `src/read/read_current_at_on_tests.rs::read_current_at_on_cases` (row: empty path)
- An invalid read path gives Other: `src/read/read_current_at_on_tests.rs::read_current_at_on_cases` (row: root itself)
- An invalid read path gives Other: `src/read/read_current_at_on_tests.rs::read_current_at_on_cases` (row: root by climbing back)

## read_within

- A file answers its bytes and their hash: `src/read/read_within_tests.rs::read_within_cases` (row: found)
- Nothing at the path answers None: `src/read/read_within_tests.rs::read_within_cases` (row: nothing there)
- A final link answers its target's bytes and hash: `src/read/read_within_tests.rs::read_within_cases` (row: link)
- A dangling final link answers None: `src/read/read_within_tests.rs::read_within_cases` (row: dangling link)
- A path climbing out of the root is Refused outside the repository root: `src/read/read_within_tests.rs::read_within_cases` (row: outside root)
- A path outside the walls is Refused outside the zone walls: `src/read/read_within_tests.rs::read_within_cases` (row: outside walls)
- A folder at the path is Refused "is a folder": `src/read/read_within_tests.rs::read_within_cases` (row: folder)
- A root escape gives OutsideRoot: `src/read/read_within_tests.rs::read_within_cases` (row: outside root)
- A wall refusal gives OutsideWalls: `src/read/read_within_tests.rs::read_within_cases` (row: outside walls)
- A folder refusal gives Other: `src/read/read_within_tests.rs::read_within_cases` (row: folder)

## current_hash_within

- A file answers the hash of its bytes: `src/read/current_hash_within_tests.rs::current_hash_within_cases` (row: found)
- Nothing at the path answers None: `src/read/current_hash_within_tests.rs::current_hash_within_cases` (row: nothing there)
- A final link answers the link hash of its text, not its target's hash: `src/read/current_hash_within_tests.rs::current_hash_within_cases` (row: link)
- A dangling final link answers the link hash of its text: `src/read/current_hash_within_tests.rs::current_hash_within_cases` (row: dangling link)
- A path climbing out of the root is Refused outside the repository root: `src/read/current_hash_within_tests.rs::current_hash_within_cases` (row: outside root)
- A path outside the walls is Refused outside the zone walls: `src/read/current_hash_within_tests.rs::current_hash_within_cases` (row: outside walls)
- A folder at the path is Refused "is a folder": `src/read/current_hash_within_tests.rs::current_hash_within_cases` (row: folder)
- A root escape gives OutsideRoot: `src/read/current_hash_within_tests.rs::current_hash_within_cases` (row: outside root)
- A wall refusal gives OutsideWalls: `src/read/current_hash_within_tests.rs::current_hash_within_cases` (row: outside walls)
- A folder refusal gives Other: `src/read/current_hash_within_tests.rs::current_hash_within_cases` (row: folder)

## BatchRecord

- Pending receipt JSON round trips in compact form: `src/record/batch_record_tests.rs::batch_record_json`
- Pending receipt JSON round trips in pretty form: `src/record/batch_record_tests.rs::batch_record_json`

## BatchState

- Pending serializes as pending: `src/record/batch_state_tests.rs::batch_state_json` (row: Pending)
- pending deserializes as Pending: `src/record/batch_state_tests.rs::batch_state_json` (row: Pending)
- Done serializes as done: `src/record/batch_state_tests.rs::batch_state_json` (row: Done)
- done deserializes as Done: `src/record/batch_state_tests.rs::batch_state_json` (row: Done)

## FileChange

- Move JSON includes the destination: `src/record/file_change_tests.rs::file_change_json` (row: Move)
- Move JSON includes both hashes: `src/record/file_change_tests.rs::file_change_json` (row: Move)
- Creation JSON includes a null destination: `src/record/file_change_tests.rs::file_change_json` (row: Write)
- Creation JSON includes a null old hash: `src/record/file_change_tests.rs::file_change_json` (row: Write)

## RecordFile

- Delete JSON carries link text instead of old content: `src/record/record_file_tests.rs::record_file_json` (row: delete link)
- Write JSON omits absent link text: `src/record/record_file_tests.rs::record_file_json` (row: write)
- Write JSON reads missing link text as absent: `src/record/record_file_tests.rs::record_file_json` (row: write)
- Move JSON carries a destination: `src/record/record_file_tests.rs::record_file_json` (row: move)
- Move JSON carries empty saved bytes: `src/record/record_file_tests.rs::record_file_json` (row: move)
- Move JSON carries a null new hash: `src/record/record_file_tests.rs::record_file_json` (row: move)

## check_walls

- Unset walls allow every path: `src/walls/check_walls_tests.rs::check_walls_cases` (row: unset)
- An empty value sets no walls: `src/walls/check_walls_tests.rs::check_walls_cases` (row: empty)
- Only empty segments set no walls: `src/walls/check_walls_tests.rs::check_walls_cases` (row: only colons)
- A wall covers itself: `src/walls/check_walls_tests.rs::check_walls_cases` (row: subpaths)
- A wall covers descendants: `src/walls/check_walls_tests.rs::check_walls_cases` (row: subpaths)
- A partial component prefix does not cover a sibling: `src/walls/check_walls_tests.rs::check_walls_cases` (row: whole components)
- Dot covers the whole repository: `src/walls/check_walls_tests.rs::check_walls_cases` (row: dot wall)
- A trailing slash on dot still covers the repository: `src/walls/check_walls_tests.rs::check_walls_cases` (row: dot slash wall)
- Empty trailing segments do not invalidate a wall: `src/walls/check_walls_tests.rs::check_walls_cases` (row: empty segment ignored)
- A parent step inside the wall is allowed: `src/walls/check_walls_tests.rs::check_walls_cases` (row: dot dot inside)
- A path climbing above the root fails even under dot: `src/walls/check_walls_tests.rs::check_walls_cases` (row: climbs out)
- Multiple parent steps cannot bypass a wall: `src/walls/check_walls_tests.rs::check_walls_cases` (row: climbs out of the wall)
- Leading slash fails under dot: `src/walls/check_walls_tests.rs::check_walls_cases` (row: absolute)
- Leading backslash fails on every platform: `src/walls/check_walls_tests.rs::check_walls_cases` (row: leading backslash)
- Drive-relative paths fail: `src/walls/check_walls_tests.rs::check_walls_cases` (row: drive path)
- Two one-letter relative walls separated by a colon both apply: `src/walls/check_walls_tests.rs::check_walls_cases` (row: two walls)
- Letter-colon-slash is one invalid drive wall: `src/walls/check_walls_tests.rs::check_walls_cases` (row: drive wall covers nothing)
- Refuse the first uncovered path in input order with `outside the zone walls: <path>`: `src/walls/check_walls_tests.rs::check_walls_cases` (row: first outside in input order)
- Backslashes separating all path components work only on Windows: `src/walls/check_walls_tests.rs::check_walls_cases` (row: backslash separator)
- A single parent step to a sibling leaves the wall: `src/walls/check_walls_tests.rs::check_walls_cases` (row: dot dot leaves the wall)
- An absolute wall covers no relative paths: `src/walls/check_walls_tests.rs::check_walls_cases` (row: absolute wall covers nothing)
- Reject a drive path with backslash: `src/walls/check_walls_tests.rs::check_walls_cases` (row: backslash drive path)
- Reject a lower-case drive with slash: `src/walls/check_walls_tests.rs::check_walls_cases` (row: lowercase drive slash path)
- Reject UNC paths: `src/walls/check_walls_tests.rs::check_walls_cases` (row: unc path)
- Letter-colon-backslash does not grant the drive letter as a wall: `src/walls/check_walls_tests.rs::check_walls_cases` (row: backslash drive wall covers nothing)
- An invalid drive wall beside a valid wall grants no extra access: `src/walls/check_walls_tests.rs::check_walls_cases` (row: drive wall beside a real wall)
- A mixed separator after the wall is part of the name off Windows: `src/walls/check_walls_tests.rs::check_walls_cases` (row: backslash in a name)
- Backslash separates wall components only on Windows: `src/walls/check_walls_tests.rs::check_walls_cases` (row: backslash wall)
- Ignore dot components in walls: `src/walls/check_walls_tests.rs::check_walls_cases` (row: dot and repeated slashes)
- Ignore empty components in walls: `src/walls/check_walls_tests.rs::check_walls_cases` (row: dot and repeated slashes)
- Ignore dot components in paths: `src/walls/check_walls_tests.rs::check_walls_cases` (row: dot and repeated slashes)
- Ignore empty components in paths: `src/walls/check_walls_tests.rs::check_walls_cases` (row: dot and repeated slashes)
- An empty path list succeeds: `src/walls/check_walls_tests.rs::check_walls_cases` (row: no paths)
- Empty segments alongside a wall do not grant access outside it: `src/walls/check_walls_tests.rs::check_walls_cases` (row: empty segments, outside)
- Normalise parent steps within a wall before matching: `src/walls/check_walls_tests.rs::check_walls_cases` (row: wall parent)
- A wall climbing above the repository covers nothing: `src/walls/check_walls_tests.rs::check_walls_cases` (row: escaping wall)
- An empty path does not match a named wall: `src/walls/check_walls_tests.rs::check_walls_cases` (row: empty path)
- A path climbing outside the walls gives OutsideWalls: `src/walls/check_walls_tests.rs::check_walls_cases` (row: climbs out)

## check_new_folders

- Report Disk against a root that cannot be canonicalised: `src/integration/check_target_tests.rs::target_resolution_failures` (row: missing root)
- Refuse a path with no file name: `src/integration/check_target_tests.rs::target_resolution_failures` (row: no file name)
- Refuse a climb after a missing parent: `src/integration/check_target_tests.rs::target_resolution_failures` (row: missing then climb)
- Refuse a climb above the repository root: `src/integration/check_target_tests.rs::target_resolution_failures` (row: above root)
- Report Disk against the requested path when parent metadata cannot be read: `src/integration/check_target_tests.rs::target_resolution_failures` (row: unreadable parent)
- Name the shallowest missing folder outside the walls: `src/integration/check_new_folders_tests.rs::check_new_folders_outcomes` (row: folder above walls)
- Make nothing when a missing folder is outside the walls: `src/integration/check_new_folders_tests.rs::check_new_folders_outcomes` (row: folder above walls)
- Allow missing parents inside the walls: `src/integration/check_new_folders_tests.rs::check_new_folders_outcomes` (row: folder inside walls)
- Do not create missing parents inside the walls: `src/integration/check_new_folders_tests.rs::check_new_folders_outcomes` (row: folder inside walls)
- Allow an existing parent: `src/integration/check_new_folders_tests.rs::check_new_folders_outcomes` (row: nothing missing)
- Do not write the destination under an existing parent: `src/integration/check_new_folders_tests.rs::check_new_folders_outcomes` (row: nothing missing)
- Leave a file among parents for target validation: `src/integration/check_new_folders_tests.rs::check_new_folders_outcomes` (row: file among parents)
- Leave the file among parents unchanged: `src/integration/check_new_folders_tests.rs::check_new_folders_outcomes` (row: file among parents)
- Reject a destination outside the walls: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: outside walls)
- Report an outward parent as a root escape before checking walls: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: outward parent first)
- Drop dot components when naming a dangling parent: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: dangling parent spelling)
- Reject a climb after a file: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: file then climb)
- Check the destination through a parent alias: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: folder alias)
- Check an outward final link at its own location: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: final outward link)
- Do not follow a dangling final link: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: final dangling link)

## check_target

- Predict Write without mutation: Replace the whole file by absolute path: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: plain file inside walls)
- Predict Create without mutation: Report Exists for a file without replacing it: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: plain file inside walls)
- Predict Delete without mutation: Remove only the named file by absolute path: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: plain file inside walls)
- Predict Write without mutation: Write a new file by relative path: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: new file inside walls)
- Predict Create without mutation: Create a new file by relative path: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: new file inside walls)
- Predict Delete without mutation: Report Missing for an absent file: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: new file inside walls)
- Predict Write without mutation: Replace the target bytes without changing the link: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: link inside root)
- Predict Create without mutation: Report Exists for a live link: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: link inside root)
- Predict Delete without mutation: Remove only the link: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: link inside root)
- Predict Write without mutation: Refuse a link pointing outside the root: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: link outside root)
- Predict Create without mutation: Report Exists even for an outward link: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: link outside root)
- Predict Delete without mutation: Remove the link without touching its external target: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: link outside root)
- Predict Write without mutation: Refuse a link whose target crosses the walls: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: link target outside walls)
- Predict Create without mutation: Report Exists even for a link crossing the walls: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: link target outside walls)
- Predict Delete without mutation: Unlink without touching the target beyond the walls: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: link target outside walls)
- Predict Write without mutation: Refuse a dangling final link: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: dangling final link)
- Predict Create without mutation: Report Exists for a dangling final link: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: dangling final link)
- Predict Delete without mutation: Remove a dangling link: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: dangling final link)
- Predict Write without mutation: Report a final loop as dangling: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: final link loop)
- Predict Create without mutation: Report Exists for a looping link: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: final link loop)
- Predict Delete without mutation: Unlink one member of a loop: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: final link loop)
- Predict Write without mutation: Report a dangling outward link as a root escape: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: dangling final link leads out)
- Predict Create without mutation: Report Exists for a dangling outward link: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: dangling final link leads out)
- Predict Delete without mutation: Remove a dangling outward link: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: dangling final link leads out)
- Predict Write without mutation: Write a missing file without walls: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: missing path without walls)
- Predict Create without mutation: Create a missing file without walls: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: missing path without walls)
- Predict Delete without mutation: Report Missing without walls: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: missing path without walls)
- Predict Write without mutation: Write the file under newly created parents inside the walls: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: missing parent)
- Predict Create without mutation: Create the file under newly created parents inside the walls: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: missing parent)
- Predict Delete without mutation: Report Missing without making folders: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: missing parent)
- Predict Write without mutation: Refuse the first missing parent above a wall: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: missing parent above the walls)
- Predict Create without mutation: Refuse the first missing parent above a wall: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: missing parent above the walls)
- Predict Delete without mutation: Report Missing even when a missing parent lies above the wall: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: missing parent above the walls)
- Predict Write without mutation: Refuse a directory at the destination: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: folder at path)
- Predict Create without mutation: Report Exists with the folder flag for a directory: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: folder at path)
- Predict Delete without mutation: Refuse a directory rather than deleting it: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: folder at path)
- Predict Write without mutation: Refuse a link resolving to a folder: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: link to a folder)
- Predict Create without mutation: Report Exists without the folder flag for a link to a folder: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: link to a folder)
- Predict Delete without mutation: Unlink a directory link without removing the directory: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: link to a folder)
- Refuse a link outside the walls even if its target is inside: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: link outside walls)
- Refuse a parent link that resolves outside the walls: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: folder link out of walls)
- Refuse a dangling parent: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: dangling folder link)
- Name the dangling parent link in the refusal: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: dangling folder link)
- Report a looping parent as dangling: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: parent link loop)
- Name the dangling parent through the caller’s alias: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: dangling link under folder alias)
- Report the root escape before any dangling link beyond it: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: outward link then dangling beyond)
- Report a dangling parent pointing outside as a root escape: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: dangling link text leads out)
- Refuse a plain path outside the walls: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: path outside walls)
- Refuse a parent link leaving the root: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: parent outside root)
- Reject a missing subtree beyond the walls: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: missing parent under link out of walls)
- Reject a missing subtree outside the root: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: missing parent under link out of root)
- Refuse a file as the immediate parent: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: parent is a file)
- Refuse a climb after a file: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: climb through a file)
- Refuse a file above missing parents: `src/integration/check_target_tests.rs::check_target_outcomes` (shared row in `target_refusal_rows::rows`: missing parent under a file)
- Report Disk against a root that cannot be canonicalised: `src/integration/check_target_tests.rs::target_resolution_failures` (row: missing root)
- Refuse a path with no file name: `src/integration/check_target_tests.rs::target_resolution_failures` (row: no file name)
- Refuse a climb after a missing parent: `src/integration/check_target_tests.rs::target_resolution_failures` (row: missing then climb)
- Refuse a climb above the repository root: `src/integration/check_target_tests.rs::target_resolution_failures` (row: above root)
- Report Disk against the requested path when parent metadata cannot be read: `src/integration/check_target_tests.rs::target_resolution_failures` (row: unreadable parent)
- Report Disk against the requested path when final metadata cannot be read: `src/integration/check_target_tests.rs::target_resolution_failures` (row: unreadable leaf)
- A single-file path with no file name is refused with Other: `src/integration/check_target_tests.rs::target_resolution_failures` (row: no file name)
- A single-file climb after a missing parent is refused with Other: `src/integration/check_target_tests.rs::target_resolution_failures` (row: missing then climb)
- Write passes the target check when only the followed metadata of the file says Other: `src/disk/memory_disk_other_at_read_tests.rs::other_at_read_rows` (row: write check passes)

## check_target_on

- Writing through a dangling link gives Link: `src/write/check_target_on_tests.rs::check_target_on_cases` (row: dangling link)
- A path under a dangling symlink gives Link: `src/write/check_target_on_tests.rs::check_target_on_cases` (row: dangling parent)

## create_atomic_within

- Report Exists for a file: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: plain file inside walls)
- Do not replace an existing file: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: plain file inside walls)
- Create a new file by relative path: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: new file inside walls)
- Report Exists for a live link: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: link inside root)
- Report Exists even for an outward link: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: link outside root)
- Report Exists even for a link crossing the walls: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: link target outside walls)
- Report Exists for a dangling final link: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling final link)
- Report Exists for a looping link: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: final link loop)
- Report Exists for a dangling outward link: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling final link leads out)
- Create a missing file without walls: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing path without walls)
- Make nested parents in the walls: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent)
- Create the file under the new parents: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent)
- Refuse the first missing parent above a wall: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent above the walls)
- Report Exists with the folder flag for a directory: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: folder at path)
- Report Exists without the folder flag for a link to a folder: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: link to a folder)
- Refuse a link outside the walls even if its target is inside: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: link outside walls)
- Refuse a parent link that resolves outside the walls: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: folder link out of walls)
- Refuse a dangling parent: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling folder link)
- Name the dangling parent link in the refusal: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling folder link)
- Report a looping parent as dangling: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: parent link loop)
- Name the dangling parent through the caller’s alias: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling link under folder alias)
- Report the root escape before any dangling link beyond it: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: outward link then dangling beyond)
- Report a dangling parent pointing outside as a root escape: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling link text leads out)
- Refuse a plain path outside the walls: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: path outside walls)
- Refuse a parent link leaving the root: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: parent outside root)
- Reject a missing subtree beyond the walls: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent under link out of walls)
- Reject a missing subtree outside the root: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent under link out of root)
- Refuse a file as the immediate parent: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: parent is a file)
- Refuse a climb after a file: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: climb through a file)
- Refuse a file above missing parents: `src/integration/create_atomic_within_tests.rs::create_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent under a file)
- Report Disk against a root that cannot be canonicalised: `src/integration/check_target_tests.rs::target_resolution_failures` (row: missing root)
- Refuse a path with no file name: `src/integration/check_target_tests.rs::target_resolution_failures` (row: no file name)
- Refuse a climb after a missing parent: `src/integration/check_target_tests.rs::target_resolution_failures` (row: missing then climb)
- Refuse a climb above the repository root: `src/integration/check_target_tests.rs::target_resolution_failures` (row: above root)
- Report Disk against the requested path when parent metadata cannot be read: `src/integration/check_target_tests.rs::target_resolution_failures` (row: unreadable parent)
- Report Disk against the requested path when final metadata cannot be read: `src/integration/check_target_tests.rs::target_resolution_failures` (row: unreadable leaf)
- Leave only the unchanged original on collision: `tests/atomic_eol.rs::atomic_eol_create_respects_existing_files_and_creates_new_files` (row: existing)
- Leave only the complete new file on success: `tests/atomic_eol.rs::atomic_eol_create_respects_existing_files_and_creates_new_files` (row: new)
- Treat successful publication as success even if cleanup leaves a temp named with the process ID and counter: `src/integration/create_atomic_tests.rs::create_atomic_keeps_target_when_temp_removal_fails`
- Use the link location rather than its target at publication: `src/integration/write_with_parents_tests.rs::write_with_parents_follows_a_final_link_only_when_asked` (argument: follow = false)
- Preserve the Exists folder flag when reporting the caller’s path: `src/write/rekey_error_tests.rs::rekey_error_changes_only_non_stale_paths` (row: exists)
- Remove newly created parents if publication fails: `src/integration/write_with_parents_tests.rs::write_with_parents_outcomes` (row: write fails)

## create_atomic_within_on

- Create a missing file with the supplied bytes: `src/integration/create_atomic_within_on_tests.rs::create_atomic_within_on_cases` (row: new file)
- Report Exists and preserve the original bytes: `src/integration/create_atomic_within_on_tests.rs::create_atomic_within_on_cases` (row: existing file)
- Refuse a path through a symlink outside the repository root: `src/integration/create_atomic_within_on_tests.rs::create_atomic_within_on_cases` (row: outside root)
- Refuse a path outside the zone walls: `src/integration/create_atomic_within_on_tests.rs::create_atomic_within_on_cases` (row: outside walls)

## delete_file_within

- Remove only the named file by absolute path: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: plain file inside walls)
- Report Missing for an absent file: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: new file inside walls)
- Remove the link: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: link inside root)
- Leave the link target intact: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: link inside root)
- Remove the outward link: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: link outside root)
- Leave its external target intact: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: link outside root)
- Unlink a link crossing the walls: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: link target outside walls)
- Leave the target beyond the walls intact: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: link target outside walls)
- Remove a dangling link: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling final link)
- Unlink one member of a loop: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: final link loop)
- Remove a dangling outward link: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling final link leads out)
- Report Missing without walls: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: missing path without walls)
- Report Missing for a missing parent: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent)
- Make no folders for a missing parent: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent)
- Report Missing even when a missing parent lies above the wall: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent above the walls)
- Refuse a directory rather than deleting it: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: folder at path)
- Unlink a directory link: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: link to a folder)
- Preserve the linked directory: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: link to a folder)
- Refuse a link outside the walls even if its target is inside: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: link outside walls)
- Refuse a parent link that resolves outside the walls: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: folder link out of walls)
- Refuse a dangling parent: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling folder link)
- Name the dangling parent link in the refusal: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling folder link)
- Report a looping parent as dangling: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: parent link loop)
- Name the dangling parent through the caller’s alias: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling link under folder alias)
- Report the root escape before any dangling link beyond it: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: outward link then dangling beyond)
- Report a dangling parent pointing outside as a root escape: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling link text leads out)
- Refuse a plain path outside the walls: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: path outside walls)
- Refuse a parent link leaving the root: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: parent outside root)
- Reject a missing subtree beyond the walls: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent under link out of walls)
- Reject a missing subtree outside the root: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent under link out of root)
- Refuse a file as the immediate parent: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: parent is a file)
- Refuse a climb after a file: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: climb through a file)
- Refuse a file above missing parents: `src/integration/delete_file_within_tests.rs::delete_file_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent under a file)
- Report Disk against a root that cannot be canonicalised: `src/integration/check_target_tests.rs::target_resolution_failures` (row: missing root)
- Refuse a path with no file name: `src/integration/check_target_tests.rs::target_resolution_failures` (row: no file name)
- Refuse a climb after a missing parent: `src/integration/check_target_tests.rs::target_resolution_failures` (row: missing then climb)
- Refuse a climb above the repository root: `src/integration/check_target_tests.rs::target_resolution_failures` (row: above root)
- Report Disk against the requested path when parent metadata cannot be read: `src/integration/check_target_tests.rs::target_resolution_failures` (row: unreadable parent)
- Report Disk against the requested path when final metadata cannot be read: `src/integration/check_target_tests.rs::target_resolution_failures` (row: unreadable leaf)
- Report Missing at the caller’s path if the file disappears before deletion: `src/write/rekey_error_tests.rs::rekey_error_changes_only_non_stale_paths` (row: missing)
- If removal encounters a directory after preflight, report a delete disk error: `src/integration/delete_file_tests.rs::delete_file_on_a_folder`
- If removal encounters a directory after preflight, preserve its children: `src/integration/delete_file_tests.rs::delete_file_on_a_folder`

## resolve_path

- Report Disk against a root that cannot be canonicalised: `src/integration/check_target_tests.rs::target_resolution_failures` (row: missing root)
- Refuse a path with no file name: `src/integration/check_target_tests.rs::target_resolution_failures` (row: no file name)
- Refuse a climb after a missing parent: `src/integration/check_target_tests.rs::target_resolution_failures` (row: missing then climb)
- Refuse a climb above the repository root: `src/integration/check_target_tests.rs::target_resolution_failures` (row: above root)
- Return the canonical parent plus the link name without following: `src/integration/resolve_path_tests.rs::resolve_path_outcomes` (row: link location)
- Return the canonical target when following: `src/integration/resolve_path_tests.rs::resolve_path_outcomes` (row: link target)
- Reject a dangling parent even without following the final entry: `src/integration/resolve_path_tests.rs::resolve_path_outcomes` (row: dangling parent, no follow)
- Reject a dangling parent when following the final entry: `src/integration/resolve_path_tests.rs::resolve_path_outcomes` (row: dangling parent, follow)
- Accept canonical absolute spelling under an alias root: `src/integration/resolve_path_tests.rs::resolve_path_canonical_spelling_under_alias_root`
- Name the dangling parent relative to the alias root: `src/integration/resolve_path_tests.rs::resolve_path_canonical_spelling_under_alias_root`
- Stop at a root escape before looking at later components: `src/integration/resolve_path_tests.rs::resolve_path_climbs_out_of_root` (row: leaves the root early)
- Reject an unrelated absolute path before reading a dangling link outside: `src/integration/resolve_path_tests.rs::resolve_path_climbs_out_of_root` (row: absolute path under neither root spelling, dangling link outside)
- Judge a rooted driveless path inside the root on Windows by the root's drive: `src/integration/resolve_path_tests.rs::resolve_path_rooted_driveless` (row: inside the root and the walls)
- Name a rooted driveless path inside the root relative to it on Windows: `src/integration/resolve_path_tests.rs::resolve_path_rooted_driveless` (row: inside the root, outside the walls)
- Judge a rooted driveless path outside the root on Windows and show it with the root's drive: `src/integration/resolve_path_tests.rs::resolve_path_rooted_driveless` (row: outside the root)
- Step to the canonical parent when still inside: `src/write/climb_up_tests.rs::climb_up_steps_to_parent_or_refuses_at_root` (row: below the canonical root)
- Allow an absolute walk to ascend before entering the root: `src/write/climb_up_tests.rs::climb_up_steps_to_parent_or_refuses_at_root` (row: outside the canonical root)
- Keep the canonical root unchanged on a refused ascent: `src/write/climb_up_tests.rs::climb_up_steps_to_parent_or_refuses_at_root` (row: at the canonical root)
- Climbing above the canonical root gives OutsideRoot: `src/write/climb_up_tests.rs::climb_up_steps_to_parent_or_refuses_at_root` (row: at the canonical root)
- Keep a relative spelling in the escape reason: `src/write/outside_root_tests.rs::outside_root_reason` (row: relative)
- Show an absolute escape relative to the supplied root: `src/write/outside_root_tests.rs::outside_root_reason` (row: absolute under root)
- Keep unrelated absolute spelling in the reason: `src/write/outside_root_tests.rs::outside_root_reason` (row: absolute elsewhere)
- Show a rooted driveless escape under the root relative to it on Windows: `src/write/outside_root_tests.rs::outside_root_reason` (row: rooted driveless under root)
- Show a rooted driveless escape elsewhere with the root's drive on Windows: `src/write/outside_root_tests.rs::outside_root_reason` (row: rooted driveless elsewhere)
- Show an absolute escape relative to the canonical root when the supplied root is an alias: `src/write/outside_root_tests.rs::outside_root_reason` (row: absolute under canonical root)
- A relative escape gives OutsideRoot: `src/write/outside_root_tests.rs::outside_root_reason` (row: relative)
- Reject a destination outside the walls: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: outside walls)
- Report an outward parent as a root escape before checking walls: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: outward parent first)
- Drop dot components when naming a dangling parent: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: dangling parent spelling)
- Reject a climb after a file: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: file then climb)
- Resolve a folder without checking its suitability for writing: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: folder)
- Resolve below a file without testing parent suitability: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: file parent)
- Canonicalise a directory alias before appending a missing name: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: folder alias)
- Return an outward link’s own location without following: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: final outward link)
- Return a dangling link’s own location without following: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: final dangling link)
- Refuse a missing final target when following: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: in/gone)
- Refuse a looping final target as dangling when following: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: in/loop)
- Reject a followed target outside the root: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: in/away)
- Report an unresolved outward target as outside the root: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: in/broken)
- Reject a followed target beyond the walls: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries` (row: in/across)
- Resolve an absolute path with missing parents inside the walls: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries`
- Do not create missing parents when resolving the absolute path: `src/integration/resolve_path_tests.rs::resolve_destination_boundaries`

## resolve_path_on

- Return the link's target when following: `src/integration/resolve_path_on_tests.rs::resolve_path_on_cases` (row: link followed)
- Return the link's own location without following: `src/integration/resolve_path_on_tests.rs::resolve_path_on_cases` (row: link not followed)
- Refuse a dangling final link when following: `src/integration/resolve_path_on_tests.rs::resolve_path_on_cases` (row: dangling with follow)
- Refuse a followed target outside the root: `src/integration/resolve_path_on_tests.rs::resolve_path_on_cases` (row: followed outside root)
- Refuse a path that climbs out of the root: `src/integration/resolve_path_on_tests.rs::resolve_path_on_cases` (row: climb outside root)

## write_atomic_within

- Replace the whole file by absolute path: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: plain file inside walls)
- Write a new file by relative path: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: new file inside walls)
- Replace the target bytes: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: link inside root)
- Leave the link unchanged when replacing target bytes: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: link inside root)
- Refuse a link pointing outside the root: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: link outside root)
- Refuse a link whose target crosses the walls: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: link target outside walls)
- Refuse a dangling final link: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling final link)
- Report a final loop as dangling: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: final link loop)
- Report a dangling outward link as a root escape: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling final link leads out)
- Write a missing file without walls: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing path without walls)
- Make nested parents in the walls: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent)
- Write the file under the new parents: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent)
- Refuse the first missing parent above a wall: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent above the walls)
- Refuse a directory at the destination: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: folder at path)
- Refuse a link resolving to a folder: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: link to a folder)
- Refuse a link outside the walls even if its target is inside: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: link outside walls)
- Refuse a parent link that resolves outside the walls: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: folder link out of walls)
- Refuse a dangling parent: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling folder link)
- Name the dangling parent link in the refusal: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling folder link)
- Report a looping parent as dangling: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: parent link loop)
- Name the dangling parent through the caller’s alias: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling link under folder alias)
- Report the root escape before any dangling link beyond it: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: outward link then dangling beyond)
- Report a dangling parent pointing outside as a root escape: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: dangling link text leads out)
- Refuse a plain path outside the walls: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: path outside walls)
- Refuse a parent link leaving the root: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: parent outside root)
- Reject a missing subtree beyond the walls: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent under link out of walls)
- Reject a missing subtree outside the root: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent under link out of root)
- Refuse a file as the immediate parent: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: parent is a file)
- Refuse a climb after a file: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: climb through a file)
- Refuse a file above missing parents: `src/integration/write_atomic_within_tests.rs::write_atomic_within_outcomes` (shared row in `target_refusal_rows::rows`: missing parent under a file)
- Report Disk against a root that cannot be canonicalised: `src/integration/check_target_tests.rs::target_resolution_failures` (row: missing root)
- Refuse a path with no file name: `src/integration/check_target_tests.rs::target_resolution_failures` (row: no file name)
- Refuse a climb after a missing parent: `src/integration/check_target_tests.rs::target_resolution_failures` (row: missing then climb)
- Refuse a climb above the repository root: `src/integration/check_target_tests.rs::target_resolution_failures` (row: above root)
- Report Disk against the requested path when parent metadata cannot be read: `src/integration/check_target_tests.rs::target_resolution_failures` (row: unreadable parent)
- Report Disk against the requested path when final metadata cannot be read: `src/integration/check_target_tests.rs::target_resolution_failures` (row: unreadable leaf)
- Preserve executable permissions on replacement: `src/integration/write_atomic_within_tests.rs::write_atomic_within_keeps_the_target_mode`
- Preserve CRLF bytes after an LF edit: `tests/atomic_eol.rs::atomic_eol_edit_preserves_file_line_endings_and_hash` (row: crlf file, lf edit)
- Preserve the corresponding CRLF file hash after an LF edit: `tests/atomic_eol.rs::atomic_eol_edit_preserves_file_line_endings_and_hash` (row: crlf file, lf edit)
- Preserve LF bytes after a CRLF edit: `tests/atomic_eol.rs::atomic_eol_edit_preserves_file_line_endings_and_hash` (row: lf file, crlf edit)
- Preserve the corresponding LF file hash after a CRLF edit: `tests/atomic_eol.rs::atomic_eol_edit_preserves_file_line_endings_and_hash` (row: lf file, crlf edit)
- Return Disk on a read-only directory: `tests/atomic_eol.rs::atomic_eol_write_read_only_directory_leaves_original_and_no_temp`
- Leave bytes unchanged on a read-only directory: `tests/atomic_eol.rs::atomic_eol_write_read_only_directory_leaves_original_and_no_temp`
- Leave no temp on a read-only directory: `tests/atomic_eol.rs::atomic_eol_write_read_only_directory_leaves_original_and_no_temp`
- If rename fails after staging, report Disk for rename: `src/integration/write_atomic_tests.rs::write_atomic_onto_a_folder`
- If rename fails after staging, discard the temp: `src/integration/write_atomic_tests.rs::write_atomic_onto_a_folder`
- If rename fails after staging, leave the destination unchanged: `src/integration/write_atomic_tests.rs::write_atomic_onto_a_folder`
- Stage complete bytes beside the target under its recovery prefix: `src/integration/write_temp_tests.rs::write_temp_outcomes` (row: beside the target)
- Retain a dotfile’s leading dot in the temp prefix: `src/integration/write_temp_tests.rs::write_temp_outcomes` (row: leading dot kept)
- Report a write error against the target if its directory disappears before staging: `src/integration/write_temp_tests.rs::write_temp_outcomes` (row: folder missing)
- Remove all newly made folders on a write failure: `src/integration/write_with_parents_tests.rs::write_with_parents_outcomes` (row: write fails)
- Keep an existing parent when rolling back new folders: `src/integration/write_with_parents_tests.rs::write_with_parents_outcomes` (row: existing folder and write fails)
- Return the created folders in creation order for batch rollback: `src/integration/write_with_parents_tests.rs::write_with_parents_outcomes` (row: write succeeds)
- Do not invoke the writer if a planned folder is now a file: `src/integration/write_with_parents_tests.rs::write_with_parents_outcomes` (row: parent is a file)
- Resolve the final link again for the actual write: `src/integration/write_with_parents_tests.rs::write_with_parents_follows_a_final_link_only_when_asked` (argument: follow = true)
- Keep newly populated folders during cleanup: `src/integration/roll_back_folders_tests.rs::remove_made_folders_keeps_non_empty_and_existing`
- Preserve the contents of newly populated folders during cleanup: `src/integration/roll_back_folders_tests.rs::remove_made_folders_keeps_non_empty_and_existing`
- Report a disk failure at the caller’s path: `src/write/rekey_error_tests.rs::rekey_error_changes_only_non_stale_paths` (row: disk)
- Preserve the disk failure’s action: `src/write/rekey_error_tests.rs::rekey_error_changes_only_non_stale_paths` (row: disk)
- Preserve the disk failure’s cause: `src/write/rekey_error_tests.rs::rekey_error_changes_only_non_stale_paths` (row: disk)
- Keep the refusal reason when reporting the caller’s path: `src/write/rekey_error_tests.rs::rekey_error_changes_only_non_stale_paths` (row: refused)
- A refusal keeps its why when reported at the caller’s path: `src/write/rekey_error_tests.rs::rekey_error_changes_only_non_stale_paths` (row: refused)

## write_atomic_within_on

- Replace the bytes of an existing file: `src/integration/write_atomic_within_on_tests.rs::write_atomic_within_on_cases` (row: replace existing)
- Refuse a path through a symlink outside the repository root: `src/integration/write_atomic_within_on_tests.rs::write_atomic_within_on_cases` (row: outside root)
- Refuse a path outside the zone walls: `src/integration/write_atomic_within_on_tests.rs::write_atomic_within_on_cases` (row: outside walls)

## link_unsupported (crate-internal)

- An unsupported link keeps its path and gives OffUnix: `src/write/link_unsupported_tests.rs::link_unsupported_keeps_path`

## refuse_target (crate-internal)

- Create onto a file gives Exists with folder false: `src/write/refuse_target_tests.rs::refuse_target_rows` (row: create_onto_file)
- Create onto a folder gives Exists with folder true: `src/write/refuse_target_tests.rs::refuse_target_rows` (row: create_onto_folder)
- Create with nothing there passes: `src/write/refuse_target_tests.rs::refuse_target_rows` (row: create_nothing)
- Delete with nothing there gives Missing: `src/write/refuse_target_tests.rs::refuse_target_rows` (row: delete_missing)
- Delete of a file passes: `src/write/refuse_target_tests.rs::refuse_target_rows` (row: delete_file)
- Delete of a folder gives Refused with reason `is a folder`: `src/write/refuse_target_tests.rs::refuse_target_rows` (row: delete_folder)
- Write onto a folder gives Refused with reason `is a folder`: `src/write/refuse_target_tests.rs::refuse_target_rows` (row: write_folder)
- Write onto a file passes: `src/write/refuse_target_tests.rs::refuse_target_rows` (row: write_file)
- Write with nothing there passes: `src/write/refuse_target_tests.rs::refuse_target_rows` (row: write_nothing)
- A folder refusal gives Other: `src/write/refuse_target_tests.rs::refuse_target_rows` (row: delete_folder)
- A folder refusal gives Other: `src/write/refuse_target_tests.rs::refuse_target_rows` (row: write_folder)

## refuse_other_entry (crate-internal)

- An entry of kind Other gives NotRegularFile: `src/disk/refuse_other_entry_tests.rs::refuse_other_entry_cases` (row: Other)

## Disk (crate-internal, MemoryDisk and RealDisk)

- metadata gives a file's length in bytes: 0 when empty, its byte count, and the grown count after an append: `src/disk/memory_disk_tests.rs::memory_disk_contract` (row: metadata_len)
- metadata gives a file's length in bytes: 0 when empty, its byte count, and the grown count after an append: `src/integration/real_disk_tests.rs::real_disk_contract` (row: metadata_len)
- metadata follows a symlink and gives the target file's length in bytes: `src/disk/memory_disk_tests.rs::memory_disk_contract` (row: metadata_link_len)
- metadata follows a symlink and gives the target file's length in bytes; the row is unix-only, so RealDisk's answer on Windows is untested: `src/integration/real_disk_tests.rs::real_disk_contract` (row: metadata_link_len)
- symlink_metadata gives a file's length in bytes: 0 when empty, its byte count, and the grown count after an append: `src/disk/memory_disk_tests.rs::memory_disk_contract` (row: symlink_metadata_len)
- symlink_metadata gives a file's length in bytes: 0 when empty, its byte count, and the grown count after an append: `src/integration/real_disk_tests.rs::real_disk_contract` (row: symlink_metadata_len)
- A hard link shares its entry: a mode set through one name is seen through the other: `src/disk/memory_disk_tests.rs::memory_disk_contract` (row: hard_link_shares)
- A hard link shares its entry: a mode set through one name is seen through the other: `src/integration/real_disk_tests.rs::real_disk_contract` (row: hard_link_shares)
- A folder renamed onto an existing empty folder replaces it on unix; MemoryDisk follows unix on every platform: `src/disk/memory_disk_tests.rs::memory_disk_contract` (row: rename_onto_empty_folder)
- A folder renamed onto an existing empty folder replaces it on unix; the row is unix-only, so RealDisk's answer on Windows is untested: `src/integration/real_disk_tests.rs::real_disk_contract` (row: rename_onto_empty_folder)
- PermissionDenied with an existing path becomes AlreadyExists: `src/disk/create_new_error_tests.rs::create_new_error_kind` (row: PermissionDenied, Ok(true))
- PermissionDenied with an absent path keeps PermissionDenied: `src/disk/create_new_error_tests.rs::create_new_error_kind` (row: PermissionDenied, Ok(false))
- A failed existence check keeps the original error: `src/disk/create_new_error_tests.rs::create_new_error_kind` (row: PermissionDenied, Err(Other))
- A missing source gives NotFound even when both names match: `src/disk/memory_disk_rename_check_tests.rs::rename_check_rows` (row: missing_same_path)
- Renaming a file to itself does nothing: `src/disk/memory_disk_rename_check_tests.rs::rename_check_rows` (row: same_file)
- Renaming a non-empty folder to itself does nothing: `src/disk/memory_disk_rename_check_tests.rs::rename_check_rows` (row: same_folder)
- A file can replace a file: `src/disk/memory_disk_rename_check_tests.rs::rename_check_rows` (row: file_onto_file)
- A file onto an empty folder gives IsADirectory: `src/disk/memory_disk_rename_check_tests.rs::rename_check_rows` (row: file_onto_folder)
- A folder onto a non-empty folder gives IsADirectory: `src/disk/memory_disk_rename_check_tests.rs::rename_check_rows` (row: folder_onto_full)
- A folder moved to a new name inside itself gives InvalidInput: `src/disk/memory_disk_rename_check_tests.rs::rename_check_rows` (row: into_subtree)
- A folder onto a file gives InvalidInput: `src/disk/memory_disk_rename_check_tests.rs::rename_check_rows` (row: folder_onto_file)
- A folder can replace an empty folder: `src/disk/memory_disk_rename_check_tests.rs::rename_check_rows` (row: folder_onto_empty)
- A non-empty destination inside the source gives IsADirectory before the subtree check: `src/disk/memory_disk_rename_check_tests.rs::rename_check_rows` (row: full_before_subtree)
- A plain name resolves from the starting folder: `src/disk/memory_disk_walk_tests.rs::walk_rows` (row: plain)
- A leading dot keeps the starting folder: `src/disk/memory_disk_walk_tests.rs::walk_rows` (row: dot)
- Two dots select the parent folder: `src/disk/memory_disk_walk_tests.rs::walk_rows` (row: parent)
- A relative link resolves from its containing folder: `src/disk/memory_disk_walk_tests.rs::walk_rows` (row: relative_link)
- An absolute link resolves from the root: `src/disk/memory_disk_walk_tests.rs::walk_rows` (row: absolute_link)
- A missing intermediate component gives NotFound: `src/disk/memory_disk_walk_tests.rs::walk_rows` (row: missing)
- Walking through a file gives NotADirectory: `src/disk/memory_disk_walk_tests.rs::walk_rows` (row: through_file)
- Walking through a folder without owner execute permission gives PermissionDenied: `src/disk/memory_disk_walk_tests.rs::walk_rows` (row: locked)
- A cyclic link exhausts the remaining count and gives Other with the message `link loop`: `src/disk/memory_disk_walk_tests.rs::walk_rows` (row: link_loop)
- The owner execute bit alone allows folder search: `src/disk/memory_disk_search_tests.rs::search_rows` (row: owner_x)
- Group and other execute bits without owner execute give PermissionDenied: `src/disk/memory_disk_search_tests.rs::search_rows` (row: no_owner_x)
- Searching a file gives NotADirectory: `src/disk/memory_disk_search_tests.rs::search_rows` (row: file)
- Searching a symlink directly gives NotADirectory: `src/disk/memory_disk_search_tests.rs::search_rows` (row: symlink)
- Searching a missing folder gives NotFound: `src/disk/memory_disk_search_tests.rs::search_rows` (row: absent)
- A folder holding a child has children: `src/disk/memory_disk_has_children_tests.rs::has_children_rows` (row: with_child)
- An empty folder has no children: `src/disk/memory_disk_has_children_tests.rs::has_children_rows` (row: empty)
- A symlink has no children of its own: `src/disk/memory_disk_has_children_tests.rs::has_children_rows` (row: symlink)
- A child of /ab is not a child of /a: `src/disk/memory_disk_has_children_tests.rs::has_children_rows` (row: prefix_sibling)
- A file under an ordinary folder keeps its path: `src/disk/memory_disk_location_in_tests.rs::location_in_rows` (row: plain)
- A missing leaf still has a location: `src/disk/memory_disk_location_in_tests.rs::location_in_rows` (row: absent_leaf)
- A final symlink keeps its own location: `src/disk/memory_disk_location_in_tests.rs::location_in_rows` (row: link_leaf_not_followed)
- A parent symlink resolves to its target folder: `src/disk/memory_disk_location_in_tests.rs::location_in_rows` (row: parent_link_followed)
- The root is its own location: `src/disk/memory_disk_location_in_tests.rs::location_in_rows` (row: root)
- A trailing .. selects the parent folder: `src/disk/memory_disk_location_in_tests.rs::location_in_rows` (row: trailing_parent)
- A missing parent gives NotFound: `src/disk/memory_disk_location_in_tests.rs::location_in_rows` (row: missing_parent)
- A file as parent gives NotADirectory: `src/disk/memory_disk_location_in_tests.rs::location_in_rows` (row: parent_is_file)
- A parent link to a file gives NotADirectory: `src/disk/memory_disk_location_in_tests.rs::location_in_rows` (row: parent_link_to_file)
- A parent without owner execute permission gives PermissionDenied: `src/disk/memory_disk_location_in_tests.rs::location_in_rows` (row: locked_parent)
- Inserting at a vacant location succeeds and stores the new node: `src/disk/memory_disk_put_tests.rs::put_rows` (row: vacant)
- Inserting at an occupied location gives AlreadyExists: `src/disk/memory_disk_put_tests.rs::put_rows` (row: occupied)
- The occupied location keeps its original node: `src/disk/memory_disk_put_tests.rs::put_rows` (row: occupied)
- After fail_read, a read of that path gives the given error kind: `src/disk/memory_disk_fail_read_tests.rs::fail_read_rows` (row: PermissionDenied, Other)
- After fail_read, metadata and symlink_metadata of that path still give the file and its length: `src/disk/memory_disk_fail_read_tests.rs::fail_read_rows` (row: metadata, symlink_metadata)
- fail_read affects only the path it names; another file still reads its bytes: `src/disk/memory_disk_fail_read_tests.rs::fail_read_rows` (row: other path)
- create_other makes an entry whose metadata and symlink_metadata give Other with length 0: `src/disk/memory_disk_create_other_tests.rs::create_other_rows` (row: metadata, symlink_metadata)
- Reading an Other entry gives InvalidInput: `src/disk/memory_disk_create_other_tests.rs::create_other_rows` (row: read)
- Appending to an Other entry gives InvalidInput: `src/disk/memory_disk_create_other_tests.rs::create_other_rows` (row: append)
- create_other at an occupied path gives AlreadyExists: `src/disk/memory_disk_create_other_tests.rs::create_other_rows` (row: duplicate)
- remove_file deletes an Other entry: `src/disk/memory_disk_create_other_tests.rs::create_other_rows` (row: removed)
- After other_at_read, symlink_metadata of that path still gives File: `src/disk/memory_disk_other_at_read_tests.rs::other_at_read_rows` (row: symlink_metadata)
- After other_at_read, metadata of that path gives Other: `src/disk/memory_disk_other_at_read_tests.rs::other_at_read_rows` (row: metadata)
- other_at_read affects only the path it names; another file still reads its bytes: `src/disk/memory_disk_other_at_read_tests.rs::other_at_read_rows` (row: other path)

## Totals

Conditions: 992

Tests: 158
