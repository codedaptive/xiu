use crate::{check_walls, WallsVerdict};

fn refused(path: &str) -> WallsVerdict {
    WallsVerdict::Refused {
        path: path.to_string(),
        reason: format!("outside the zone walls: {path}"),
    }
}

#[test]
fn check_walls_answers_each_row() {
    let allowed = WallsVerdict::Allowed;
    let rows: Vec<(&str, Option<&str>, Vec<&str>, WallsVerdict)> = vec![
        ("absent walls", None, vec!["/x", "../y"], allowed.clone()),
        ("empty walls", Some(""), vec!["/x"], allowed.clone()),
        ("only empty segments", Some(":::"), vec!["/x"], allowed.clone()),
        ("no paths", Some("crates/refactor"), vec![], allowed.clone()),
        ("inside", Some("crates/refactor"), vec!["crates/refactor/src/x.rs"], allowed.clone()),
        ("the wall itself", Some("crates/refactor"), vec!["crates/refactor"], allowed.clone()),
        (
            "outside",
            Some("crates/refactor"),
            vec!["crates/files/x.rs"],
            WallsVerdict::Refused {
                path: "crates/files/x.rs".to_string(),
                reason: "outside the zone walls: crates/files/x.rs".to_string(),
            },
        ),
        (
            "component prefix",
            Some("crates/ref"),
            vec!["crates/refactor/x.rs"],
            refused("crates/refactor/x.rs"),
        ),
        ("dotdot climbs out", Some("crates/refactor"), vec!["../x"], refused("../x")),
        ("dotdot climbs out of a wall", Some("."), vec!["a/../../x"], refused("a/../../x")),
        (
            "dotdot leaves the wall",
            Some("crates/refactor"),
            vec!["crates/refactor/../files/x.rs"],
            refused("crates/refactor/../files/x.rs"),
        ),
        (
            "dotdot stays inside",
            Some("crates/refactor"),
            vec!["crates/refactor/../refactor/x.rs"],
            allowed.clone(),
        ),
        (
            "second wall",
            Some("crates/files:crates/refactor"),
            vec!["crates/refactor/x.rs"],
            allowed.clone(),
        ),
        (
            "in neither wall",
            Some("crates/files:crates/refactor"),
            vec!["crates/cli/x.rs"],
            refused("crates/cli/x.rs"),
        ),
        (
            "first outside named",
            Some("crates/refactor"),
            vec!["crates/refactor/a.rs", "b/x.rs", "c/y.rs"],
            refused("b/x.rs"),
        ),
        (
            "backslash path",
            Some("crates/refactor"),
            vec!["crates\\refactor\\x.rs"],
            allowed.clone(),
        ),
        ("backslash wall", Some("crates\\refactor"), vec!["crates/refactor/x.rs"], allowed.clone()),
        (
            "dot and repeated slash",
            Some("./crates//refactor/"),
            vec!["./crates/refactor//./x.rs"],
            allowed.clone(),
        ),
        ("absolute slash", Some("."), vec!["/x"], refused("/x")),
        ("absolute drive", Some("."), vec!["C:\\x"], refused("C:\\x")),
        ("absolute drive slash", Some("."), vec!["c:/x"], refused("c:/x")),
        ("absolute unc", Some("."), vec!["\\\\server\\x"], refused("\\\\server\\x")),
        (
            "absolute wall covers nothing",
            Some("/crates"),
            vec!["crates/x.rs"],
            refused("crates/x.rs"),
        ),
        (
            "empty segments ignored",
            Some("::crates/refactor:"),
            vec!["crates/refactor/x.rs"],
            allowed.clone(),
        ),
        ("empty segments, outside", Some("::crates/refactor:"), vec!["x.rs"], refused("x.rs")),
        ("drive wall covers nothing", Some("C:\\crates"), vec!["C/x.rs"], refused("C/x.rs")),
        (
            "drive wall beside a real wall",
            Some("crates/refactor:C:\\x"),
            vec!["crates/refactor/a.rs", "C/x.rs"],
            refused("C/x.rs"),
        ),
        ("one-letter folders stay walls", Some("a:b"), vec!["a/x.rs", "b/y.rs"], allowed.clone()),
        ("dot covers the repo", Some("."), vec!["a.rs", "crates/files/x.rs"], allowed.clone()),
        ("dot slash covers the repo", Some("./"), vec!["a.rs"], allowed),
    ];
    for (name, walls, paths, expected) in rows {
        assert_eq!(check_walls(walls, &paths), expected, "row: {name}");
    }
}
