//! The library's tests that touch the disk: each works on real files in a scratch folder, so they run in the
//! integration group, not the unit group.

mod create_atomic_tests;
mod delete_file_tests;
mod hash_file_tests;
mod read_current_tests;
mod scratch_dir_tests;
mod write_atomic_tests;
mod write_temp_tests;
