// codechi:test zit
use super::scratch_dir::ScratchDir;
use crate::disk::RealDisk;
use crate::write::write_temp::write_temp;
use crate::FilesError;
use std::fs;

#[test]
fn write_temp_outcomes() {
    let dir = ScratchDir::new();
    let cases = [
        ("beside the target", "target", "written .target.xiu-tmp-"),
        ("leading dot kept", ".env", "written ..env.xiu-tmp-"),
        ("folder missing", "absent/target", "disk write"),
    ];
    for (name, file, expected) in cases {
        let target = dir.path().join(file);
        let outcome = match write_temp(&RealDisk, &target, b"new bytes\n") {
            Ok(temp) => {
                assert_eq!(temp.parent(), target.parent(), "{name}");
                assert_eq!(fs::read(&temp).unwrap(), b"new bytes\n", "{name}");
                let temp_name = temp.file_name().unwrap().to_string_lossy().into_owned();
                fs::remove_file(&temp).unwrap();
                let prefix_end = temp_name.find(".xiu-tmp-").unwrap() + ".xiu-tmp-".len();
                format!("written {}", &temp_name[..prefix_end])
            }
            Err(FilesError::Disk { path, action, .. }) if path == target => format!("disk {action}"),
            Err(other) => format!("{other:?}"),
        };
        assert_eq!(outcome, expected, "{name}");
        let left: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert!(left.is_empty(), "{name}: {left:?}");
    }
}
