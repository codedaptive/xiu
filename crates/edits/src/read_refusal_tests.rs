use crate::read_refusal::read_refusal;
use crate::EditSymbolRefusal;
use files::FilesError;
use std::io::{Error, ErrorKind};
use std::path::Path;

#[test]
fn read_refusal_replaces_only_the_disk_path() {
    let disk = FilesError::Disk {
        path: "/abs/src/a.rs".into(), action: "read", source: Error::new(ErrorKind::PermissionDenied, "denied"),
    };
    for (name, error) in [("disk", disk), ("missing", FilesError::Missing { path: "x".into() })] {
        match (name, read_refusal(error, Path::new("src/a.rs"))) {
            ("disk", EditSymbolRefusal::Disk(FilesError::Disk { path, action: "read", source })) => {
                assert_eq!(path, Path::new("src/a.rs"));
                assert_eq!(source.kind(), ErrorKind::PermissionDenied);
                assert_eq!(source.to_string(), "denied");
            }
            ("missing", EditSymbolRefusal::Disk(FilesError::Missing { path })) => assert_eq!(path, Path::new("x")),
            (_, got) => panic!("{name}: {got:?}"),
        }
    }
}
