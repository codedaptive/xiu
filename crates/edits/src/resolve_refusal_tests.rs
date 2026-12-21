// codechi:test zut
use crate::resolve_refusal::resolve_refusal;
use crate::{EditSymbolRefusal, Outcome, RefusalCause};
use files::FilesError;
use std::io::{Error, ErrorKind};
use std::path::Path;

#[test]
fn resolve_refusal_answers_only_refused_paths() {
    let refused = FilesError::refused(Path::new("src/a.rs"), "outside the zone walls: src/a.rs");
    let disk = FilesError::Disk {
        path: "/abs/src/a.rs".into(), action: "read", source: Error::new(ErrorKind::PermissionDenied, "denied"),
    };
    for (name, error) in [("refused", refused), ("disk", disk)] {
        match (name, resolve_refusal(error)) {
            ("refused", EditSymbolRefusal::Answer { cause, outcome: Outcome::Refused, reason, candidates }) => {
                assert_eq!(cause, RefusalCause::PathRefused);
                assert_eq!(reason, "src/a.rs: outside the zone walls: src/a.rs");
                assert!(candidates.is_empty());
            }
            ("disk", EditSymbolRefusal::Disk(FilesError::Disk { path, action: "read", source })) => {
                assert_eq!(path, Path::new("/abs/src/a.rs"));
                assert_eq!(source.kind(), ErrorKind::PermissionDenied);
            }
            (_, got) => panic!("{name}: {got:?}"),
        }
    }
}
