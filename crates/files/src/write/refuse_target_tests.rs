// codechi:test zut
use super::refuse_target::refuse_target;
use super::target_op::TargetOp::{Create, Delete, Write};
use crate::FilesError;
use std::path::Path;

#[test]
fn refuse_target_rows() {
    enum Expected { Allowed, Exists(bool), Missing, Refused }
    use Expected::{Allowed, Exists, Missing, Refused};

    for (name, op, found, expected) in [
        ("create_onto_file", Create, Some(false), Exists(false)),
        ("create_onto_folder", Create, Some(true), Exists(true)),
        ("create_nothing", Create, None, Allowed),
        ("delete_missing", Delete, None, Missing),
        ("delete_file", Delete, Some(false), Allowed),
        ("delete_folder", Delete, Some(true), Refused),
        ("write_folder", Write, Some(true), Refused),
        ("write_file", Write, Some(false), Allowed),
        ("write_nothing", Write, None, Allowed),
    ] {
        let target = Path::new(name);
        let result = refuse_target(target, op, found);
        let correct = match (expected, &result) {
            (Allowed, Ok(())) => true,
            (Exists(flag), Err(FilesError::Exists { path, folder })) => path == target && *folder == flag,
            (Missing, Err(FilesError::Missing { path })) => path == target,
            (Refused, Err(FilesError::Refused { path, reason, why: crate::RefusedWhy::Other })) => path == target && reason == "is a folder",
            _ => false,
        };
        assert!(correct, "{name}: {result:?}");
    }
}
