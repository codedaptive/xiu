use super::plan_target_file_tests::{Row, rust};

pub(super) fn rows() -> Vec<Row> {
    vec![
        Row {
            name: "all references in parent",
            references: &[("src/lib.rs", Some("app")), ("src/lib.rs", Some("app"))],
            expected: rust(0, "mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "no references",
            expected: rust(0, "mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "reference elsewhere in crate",
            references: &[("src/store.rs", Some("app"))],
            expected: rust(0, "pub(crate) mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "reference in another crate wins",
            references: &[
                ("src/lib.rs", Some("app")),
                ("src/store.rs", Some("app")),
                ("other/src/lib.rs", Some("other")),
            ],
            expected: rust(0, "pub mod receipt;"),
            ..Row::default()
        },
    ]
}
