use super::TargetRefusal;
use super::plan_target_file_tests::{Row, rust};

pub(super) fn rows() -> Vec<Row> {
    vec![
        Row {
            name: "new file under lib.rs",
            parent_lines: &["//! library", "mod a;", "mod b;"],
            expected: rust(3, "mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "new file under mod.rs",
            module: "crate::store::receipt",
            parent: Some("src/store/mod.rs"),
            parent_lines: &["mod stock;", "pub use stock::Stock;"],
            expected: rust(1, "mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "new file visible elsewhere in crate",
            parent_lines: &["mod stock;"],
            references: &[("src/other.rs", Some("app"))],
            expected: rust(1, "pub(crate) mod receipt;"),
            ..Row::default()
        },
        Row {
            name: "crate root has no parent",
            parent: None,
            expected: Err(TargetRefusal::CrateRoot),
            ..Row::default()
        },
        Row {
            name: "parent clash passes through",
            parent_lines: &["mod stock;", "mod receipt;"],
            expected: Err(TargetRefusal::ModClash { line: 2, name: "receipt".into() }),
            ..Row::default()
        },
    ]
}
