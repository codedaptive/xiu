use super::plan_target_file_tests::{Row, python};

pub(super) fn rows() -> Vec<Row> {
    vec![
        Row {
            name: "folder and siblings lack init",
            language: "python",
            module: "pkg.receipt",
            folder_has_init: false,
            siblings_have_init: false,
            expected: python(false),
            ..Row::default()
        },
        Row {
            name: "create init when siblings have one",
            language: "python",
            module: "pkg.receipt",
            folder_has_init: false,
            siblings_have_init: true,
            expected: python(true),
            ..Row::default()
        },
        Row {
            name: "folder has init but siblings lack it",
            language: "python",
            module: "pkg.receipt",
            folder_has_init: true,
            siblings_have_init: false,
            expected: python(false),
            ..Row::default()
        },
        Row {
            name: "folder and siblings have init",
            language: "python",
            module: "pkg.receipt",
            folder_has_init: true,
            siblings_have_init: true,
            expected: python(false),
            ..Row::default()
        },
    ]
}
