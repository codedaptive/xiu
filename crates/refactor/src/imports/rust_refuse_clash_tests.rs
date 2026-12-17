// codechi:test zit
// tests for rust_refuse_clash.rs

use super::ImportRefusal;
use super::import_name::ImportName;
use super::rust_refuse_clash::rust_refuse_clash;
use super::rust_use::RustUse;

// One row: its name, whether `use crate::old::receipt;` at line 1 is among the uses and the old entries, the other
// uses (line, module, entries as name and alias), the expected answer. The item is `receipt`, moved from
// `crate::old` to `crate::new`.
type Entries = Vec<(&'static str, Option<&'static str>)>;
type Row = (&'static str, bool, Vec<(usize, &'static str, Entries)>, Result<(), ImportRefusal>);

fn rust_use(line: usize, module: &str, entries: &[(&str, Option<&str>)]) -> RustUse {
    let names = (entries.iter())
        .map(|(name, alias)| ImportName { name: name.to_string(), alias: alias.map(str::to_string), line })
        .collect();
    RustUse { module: module.to_string(), names, trailing: String::new() }
}

#[test]
fn rust_refuse_clash_rows() {
    let same = |line| Err(ImportRefusal::UnsafeForm { line, form: "a different item of the same name" });
    let rows: Vec<Row> = vec![
        ("no clash", false, vec![(2, "crate::other", vec![("ledger", None)])], Ok(())),
        ("a third module's entry binding the name", true, vec![(2, "crate::other", vec![("receipt", None)])], same(2)),
        ("an old item aliased to the name", true, vec![(3, "crate::old", vec![("ledger", Some("receipt"))])], same(3)),
        ("the item itself from the new module", true, vec![(4, "crate::new", vec![("receipt", None)])], Ok(())),
    ];
    let failures: Vec<String> = (rows.into_iter())
        .filter_map(|(name, with_old, others, expected)| {
            let old = rust_use(1, "crate::old", &[("receipt", None)]);
            let olds = if with_old { vec![(old.clone(), old.names[0].clone())] } else { vec![] };
            let mut uses: Vec<(usize, RustUse)> = if with_old { vec![(1, old)] } else { vec![] };
            uses.extend(others.iter().map(|(line, module, entries)| (*line, rust_use(*line, module, entries))));
            let answer = rust_refuse_clash(&uses, &olds, "receipt", ["crate::old", "crate::new"]);
            (answer != expected).then(|| format!("row {name:?}: {answer:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
