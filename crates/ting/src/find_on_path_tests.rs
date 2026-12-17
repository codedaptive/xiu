// codechi:test zut
use crate::find_on_path::find_on_path;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

fn path_of(directories: &[&str]) -> OsString {
    std::env::join_paths(directories).expect("test PATH joins")
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

#[test]
fn find_on_path_rows() {
    let files: [PathBuf; 4] = [
        PathBuf::from_iter(["dir_b", "ccting"]),
        PathBuf::from_iter(["dir_c", "ccting"]),
        PathBuf::from_iter(["dir_d", "ccting.exe"]),
        PathBuf::from_iter(["dir_d", "ccting.COM"]),
    ];
    let is_file = |candidate: &Path| files.iter().any(|file| file == candidate);
    let rows: [(&str, OsString, Vec<String>, Option<PathBuf>); 5] = [
        ("not found", path_of(&["dir_a"]), names(&["ccting"]), None),
        (
            "found in the second dir",
            path_of(&["dir_a", "dir_b"]),
            names(&["ccting"]),
            Some(PathBuf::from_iter(["dir_b", "ccting"])),
        ),
        (
            "first dir wins",
            path_of(&["dir_c", "dir_b"]),
            names(&["ccting"]),
            Some(PathBuf::from_iter(["dir_c", "ccting"])),
        ),
        (
            "earlier name wins in one dir",
            path_of(&["dir_d"]),
            names(&["ccting.exe", "ccting.COM"]),
            Some(PathBuf::from_iter(["dir_d", "ccting.exe"])),
        ),
        ("empty path", OsString::new(), names(&["ccting"]), None),
    ];
    for (case, path, list, expected) in rows {
        assert_eq!(find_on_path(&path, &list, &is_file), expected, "{case}");
    }
}
