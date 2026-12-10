use crate::{check_walls, WallsVerdict};

fn refused(path: &str) -> WallsVerdict {
    WallsVerdict::Refused {
        path: path.to_string(),
        reason: format!("outside the zone walls: {path}"),
    }
}

/// The OS a row's verdict holds on: '\' is a separator only on Windows.
#[derive(Clone, Copy)]
enum Os {
    Any,
    Windows,
    Unix,
}

impl Os {
    fn runs_here(self) -> bool {
        match self {
            Os::Any => true,
            Os::Windows => cfg!(windows),
            Os::Unix => !cfg!(windows),
        }
    }
}

/// The OS, the row's name, the walls value, the paths and the expected verdict.
type Row = (Os, &'static str, Option<&'static str>, Vec<&'static str>, WallsVerdict);

#[test]
fn check_walls_answers_each_row() {
    let allowed = WallsVerdict::Allowed;
    let rows: Vec<Row> = vec![
        (Os::Any, "absent walls", None, vec!["/x", "../y"], allowed.clone()),
        (Os::Any, "empty walls", Some(""), vec!["/x"], allowed.clone()),
        (Os::Any, "only empty segments", Some(":::"), vec!["/x"], allowed.clone()),
        (Os::Any, "no paths", Some("crates/refactor"), vec![], allowed.clone()),
        (
            Os::Any,
            "inside",
            Some("crates/refactor"),
            vec!["crates/refactor/src/x.rs"],
            allowed.clone(),
        ),
        (
            Os::Any,
            "the wall itself",
            Some("crates/refactor"),
            vec!["crates/refactor"],
            allowed.clone(),
        ),
        (
            Os::Any,
            "outside",
            Some("crates/refactor"),
            vec!["crates/files/x.rs"],
            WallsVerdict::Refused {
                path: "crates/files/x.rs".to_string(),
                reason: "outside the zone walls: crates/files/x.rs".to_string(),
            },
        ),
        (
            Os::Any,
            "component prefix",
            Some("crates/ref"),
            vec!["crates/refactor/x.rs"],
            refused("crates/refactor/x.rs"),
        ),
        (Os::Any, "dotdot climbs out", Some("crates/refactor"), vec!["../x"], refused("../x")),
        (
            Os::Any,
            "dotdot climbs out of a wall",
            Some("."),
            vec!["a/../../x"],
            refused("a/../../x"),
        ),
        (
            Os::Any,
            "dotdot leaves the wall",
            Some("crates/refactor"),
            vec!["crates/refactor/../files/x.rs"],
            refused("crates/refactor/../files/x.rs"),
        ),
        (
            Os::Any,
            "dotdot stays inside",
            Some("crates/refactor"),
            vec!["crates/refactor/../refactor/x.rs"],
            allowed.clone(),
        ),
        (
            Os::Any,
            "second wall",
            Some("crates/files:crates/refactor"),
            vec!["crates/refactor/x.rs"],
            allowed.clone(),
        ),
        (
            Os::Any,
            "in neither wall",
            Some("crates/files:crates/refactor"),
            vec!["crates/cli/x.rs"],
            refused("crates/cli/x.rs"),
        ),
        (
            Os::Any,
            "first outside named",
            Some("crates/refactor"),
            vec!["crates/refactor/a.rs", "b/x.rs", "c/y.rs"],
            refused("b/x.rs"),
        ),
        (
            Os::Windows,
            "backslash path",
            Some("crates/refactor"),
            vec!["crates\\refactor\\x.rs"],
            allowed.clone(),
        ),
        (
            Os::Windows,
            "backslash wall",
            Some("crates\\refactor"),
            vec!["crates/refactor/x.rs"],
            allowed.clone(),
        ),
        (
            Os::Unix,
            "backslash in a unix name",
            Some("crates/refactor"),
            vec!["crates/refactor\\x.rs"],
            refused("crates/refactor\\x.rs"),
        ),
        (
            Os::Unix,
            "all-backslash path is one unix name at the root",
            Some("crates/refactor"),
            vec!["crates\\refactor\\x.rs"],
            refused("crates\\refactor\\x.rs"),
        ),
        (
            Os::Unix,
            "backslash wall is one unix name",
            Some("crates\\refactor"),
            vec!["crates/refactor/x.rs"],
            refused("crates/refactor/x.rs"),
        ),
        (
            Os::Any,
            "dot and repeated slash",
            Some("./crates//refactor/"),
            vec!["./crates/refactor//./x.rs"],
            allowed.clone(),
        ),
        (Os::Any, "absolute slash", Some("."), vec!["/x"], refused("/x")),
        (Os::Any, "absolute drive", Some("."), vec!["C:\\x"], refused("C:\\x")),
        (Os::Any, "absolute drive slash", Some("."), vec!["c:/x"], refused("c:/x")),
        (Os::Any, "absolute unc", Some("."), vec!["\\\\server\\x"], refused("\\\\server\\x")),
        (
            Os::Any,
            "absolute wall covers nothing",
            Some("/crates"),
            vec!["crates/x.rs"],
            refused("crates/x.rs"),
        ),
        (
            Os::Any,
            "empty segments ignored",
            Some("::crates/refactor:"),
            vec!["crates/refactor/x.rs"],
            allowed.clone(),
        ),
        (
            Os::Any,
            "empty segments, outside",
            Some("::crates/refactor:"),
            vec!["x.rs"],
            refused("x.rs"),
        ),
        (
            Os::Any,
            "drive wall covers nothing",
            Some("C:\\crates"),
            vec!["C/x.rs"],
            refused("C/x.rs"),
        ),
        (
            Os::Any,
            "drive wall beside a real wall",
            Some("crates/refactor:C:\\x"),
            vec!["crates/refactor/a.rs", "C/x.rs"],
            refused("C/x.rs"),
        ),
        (
            Os::Any,
            "one-letter folders stay walls",
            Some("a:b"),
            vec!["a/x.rs", "b/y.rs"],
            allowed.clone(),
        ),
        (
            Os::Any,
            "dot covers the repo",
            Some("."),
            vec!["a.rs", "crates/files/x.rs"],
            allowed.clone(),
        ),
        (Os::Any, "dot slash covers the repo", Some("./"), vec!["a.rs"], allowed),
    ];
    for (_, name, walls, paths, expected) in rows.into_iter().filter(|row| row.0.runs_here()) {
        assert_eq!(check_walls(walls, &paths), expected, "row: {name}");
    }
}
