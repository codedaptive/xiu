use crate::check_index_root::check_index_root;
use crate::ting_error::TingError;
use std::path::Path;

#[test]
fn check_index_root_rows() {
    let root = Path::new("/private/var/walkup/parent/child");
    let rows = [
        (
            "matching folder",
            r#"{"id":"src/lib.rs::f","indexState":[{"folder":"/private/var/walkup/parent/child","revision":null,"writes":1}]}"#,
            Ok(()),
        ),
        (
            "parent folder",
            r#"{"id":"src/lib.rs::parent_fn","file":"src/lib.rs","indexState":[{"folder":"/private/var/walkup/parent","revision":null,"writes":1}]}"#,
            Err(TingError::OutsideRepo { index: "/private/var/walkup/parent".to_string() }),
        ),
        (
            "second layer matches",
            r#"{"indexState":[{"folder":"/private/var/walkup/parent","revision":null,"writes":1},{"folder":"/private/var/walkup/parent/child","revision":"abc","writes":0}]}"#,
            Ok(()),
        ),
        ("no indexState", r#"{"parses":true}"#, Ok(())),
        ("not JSON", "no index here", Ok(())),
        ("empty indexState", r#"{"indexState":[]}"#, Err(TingError::OutsideRepo { index: String::new() })),
    ];
    for (name, text, expected) in rows {
        assert_eq!(check_index_root(text, root), expected, "row {name}");
    }
}
