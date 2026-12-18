// codechi:test zut
use super::stand_in_host::StandInHost;
use crate::locate_ccting::locate_ccting;
use std::path::PathBuf;

#[test]
fn locate_ccting_rows() {
    let rows = [
        (None, "ccting", None),
        #[cfg(not(windows))]
        (Some("a:b"), "b/ccting", Some("b/ccting")),
        #[cfg(not(windows))]
        (Some("a:b"), "b/ccting.CMD", None),
        #[cfg(windows)]
        (Some("a;b"), "b/ccting.exe", Some("b/ccting.exe")),
        #[cfg(windows)]
        (Some("a;b"), "b/ccting.CMD", Some("b/ccting.CMD")),
    ];
    for (path, file, expected) in rows {
        let mut host = StandInHost {
            vars: [("PATHEXT", ".CMD".into())].into(),
            files: [file.into()].into(),
            root: Ok("repo".into()),
            directory: true,
        };
        if let Some(value) = path {
            host.vars.insert("PATH", value.into());
        }
        assert_eq!(locate_ccting(&host), expected.map(PathBuf::from), "{path:?} {file}");
    }
}
