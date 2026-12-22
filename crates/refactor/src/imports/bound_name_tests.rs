// codechi:test zut
// tests for bound_name.rs

use super::bound_name::bound_name;
use super::import_name::ImportName;

#[test]
fn bound_name_rows() {
    let rows: [(&str, Option<&str>, &str); 2] = [
        ("an entry with an alias binds the alias", Some("r"), "r"),
        ("an entry without an alias binds its name", None, "receipt"),
    ];
    let failures: Vec<String> = (rows.into_iter())
        .filter_map(|(name, alias, expected)| {
            let entry = ImportName { name: "receipt".to_string(), alias: alias.map(str::to_string), line: 1 };
            let answer = bound_name(&entry);
            (answer != expected).then(|| format!("row {name:?}: {answer:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
