// codechi:test zut
use crate::parse::check_index_root;
use crate::ting_error::TingError;
use std::path::Path;

#[test]
fn check_index_root_rows() {
    let mac = "/private/var/walkup/parent/child";
    let rows = [
        (
            "matching folder",
            mac,
            r#"{"id":"src/lib.rs::f","indexState":[{"folder":"/private/var/walkup/parent/child","revision":null,"writes":1}]}"#,
            Ok(()),
        ),
        (
            "parent folder",
            mac,
            r#"{"id":"src/lib.rs::parent_fn","file":"src/lib.rs","indexState":[{"folder":"/private/var/walkup/parent","revision":null,"writes":1}]}"#,
            Err(TingError::OutsideRepo { index: "/private/var/walkup/parent".to_string() }),
        ),
        (
            "second layer matches",
            mac,
            r#"{"indexState":[{"folder":"/private/var/walkup/parent","revision":null,"writes":1},{"folder":"/private/var/walkup/parent/child","revision":"abc","writes":0}]}"#,
            Ok(()),
        ),
        ("no indexState", mac, r#"{"parses":true}"#, Ok(())),
        (
            "layers without folder strings",
            mac,
            r#"{"indexState":[{},{"folder":null}]}"#,
            Err(TingError::OutsideRepo { index: String::new() }),
        ),
        ("not JSON", mac, "no index here", Ok(())),
        ("empty indexState", mac, r#"{"indexState":[]}"#, Err(TingError::OutsideRepo { index: String::new() })),
        ("plain answer, verbatim root", r"\\?\C:\repo", r#"{"indexState":[{"folder":"C:\\repo"}]}"#, Ok(())),
        ("verbatim answer, plain root", r"C:\repo", r#"{"indexState":[{"folder":"\\\\?\\C:\\repo"}]}"#, Ok(())),
        ("drive letter case", r"\\?\C:\repo", r#"{"indexState":[{"folder":"c:\\repo"}]}"#, Ok(())),
        (
            "plain UNC answer, verbatim UNC root",
            r"\\?\UNC\server\share\repo",
            r#"{"indexState":[{"folder":"\\\\server\\share\\repo"}]}"#,
            Ok(()),
        ),
        (
            "verbatim UNC answer, plain UNC root",
            r"\\server\share\repo",
            r#"{"indexState":[{"folder":"\\\\?\\UNC\\server\\share\\repo"}]}"#,
            Ok(()),
        ),
        (
            "other folder, verbatim root",
            r"\\?\C:\repo",
            r#"{"indexState":[{"folder":"C:\\other"}]}"#,
            Err(TingError::OutsideRepo { index: r"C:\other".to_string() }),
        ),
        (
            "other drive, verbatim root",
            r"\\?\C:\repo",
            r#"{"indexState":[{"folder":"D:\\repo"}]}"#,
            Err(TingError::OutsideRepo { index: r"D:\repo".to_string() }),
        ),
    ];
    for (name, root, text, expected) in rows {
        assert_eq!(check_index_root(text, Path::new(root)), expected, "row {name}");
    }
}
