//! The library's tests that touch the disk: each works on real files in a scratch folder, so they run in the
//! integration group, not the unit group.

mod apply_batch_tests;
mod apply_batch_within_tests;
mod apply_item_tests;
mod create_atomic_tests;
mod create_atomic_within_tests;
mod current_hash_tests;
mod delete_file_tests;
mod delete_file_within_tests;
mod done_changes_tests;
mod done_record_tests;
mod finished_record_within_tests;
mod hash_file_tests;
mod pending_records_tests;
mod plan_batch_tests;
mod plan_recovery_report_tests;
mod plan_recovery_tests;
mod plan_undo_tests;
mod prepare_batch_tests;
mod read_current_tests;
mod read_record_tests;
mod recover_record_tests;
mod recover_report_tests;
mod recover_tests;
mod recover_within_tests;
mod restore_record_tests;
mod restore_record_within_tests;
mod restore_side_tests;
mod scratch_dir_tests;
mod sweep_temps_tests;
mod undo_batch_tests;
mod undo_batch_within_tests;
mod write_atomic_tests;
mod write_atomic_within_tests;
mod write_record_tests;
mod write_temp_tests;
