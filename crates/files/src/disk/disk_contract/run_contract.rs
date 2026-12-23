use super::append_rows::append_rows;
use super::canonicalize_rows::canonicalize_rows;
use super::create_dir_all_rows::create_dir_all_rows;
use super::create_dir_rows::create_dir_rows;
use super::hard_link_rows::hard_link_rows;
use super::metadata_rows::metadata_rows;
use super::read_dir_rows::read_dir_rows;
use super::read_link_rows::read_link_rows;
use super::read_rows::read_rows;
use super::remove_dir_rows::remove_dir_rows;
use super::remove_file_rows::remove_file_rows;
use super::rename_rows::rename_rows;
use super::set_mode_rows::set_mode_rows;
use super::symlink_metadata_rows::symlink_metadata_rows;
use super::symlink_rows::symlink_rows;
use super::write_new_rows::write_new_rows;
use super::row::Row;
use crate::disk::Disk;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

pub(crate) fn run_contract(disk: &dyn Disk, root: &Path, skip_unix: bool) {
    let mut failures = Vec::new();
    for (name, unix_only, row) in contract_rows() {
        if skip_unix && unix_only {
            continue;
        }
        let result = catch_unwind(AssertUnwindSafe(|| {
            let folder = root.join(name);
            disk.create_dir(&folder).unwrap();
            row(disk, &folder);
        }));
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "disk contract rows failed: {}", failures.join(", "));
}

fn contract_rows() -> Vec<Row> {
    [
        read_rows(),
        write_new_rows(),
        append_rows(),
        symlink_metadata_rows(),
        metadata_rows(),
        read_link_rows(),
        canonicalize_rows(),
        read_dir_rows(),
        create_dir_rows(),
        create_dir_all_rows(),
        remove_dir_rows(),
        remove_file_rows(),
        rename_rows(),
        hard_link_rows(),
        symlink_rows(),
        set_mode_rows(),
    ]
    .concat()
}
