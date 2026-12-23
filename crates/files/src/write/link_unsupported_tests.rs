// codechi:test zut
use super::link_unsupported::link_unsupported;
use crate::{FilesError, RefusedWhy};
use std::path::Path;

#[test]
fn link_unsupported_keeps_path() {
    match link_unsupported(Path::new("src/link")) {
        FilesError::Refused { path, why, .. } => {
            assert_eq!(path, Path::new("src/link"));
            assert_eq!(why, RefusedWhy::OffUnix);
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
}
