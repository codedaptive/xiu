// codechi:test zit

use super::import_name::ImportName;
use super::rust_read_touching::rust_read_touching;
use super::rust_use::RustUse;
use super::ImportRefusal;
use ting::ImportLine;

type Row = (&'static str, &'static str, Vec<&'static str>, Result<Vec<(usize, RustUse)>, ImportRefusal>);

fn picked(module: &str, names: &[&str]) -> Result<Vec<(usize, RustUse)>, ImportRefusal> {
    let names = (names.iter())
        .map(|name| ImportName { name: name.to_string(), alias: None, line: 7 })
        .collect();
    Ok(vec![(7, RustUse { module: module.to_string(), names, trailing: String::new() })])
}

#[test]
fn rust_read_touching_rows() {
    let glob = Err(ImportRefusal::UnsafeForm { line: 7, form: "a glob import" });
    let unreadable = Err(ImportRefusal::UnsafeForm { line: 7, form: "a use form the writer does not read" });
    let rows: Vec<Row> = vec![
        ("tab before old glob", "use\tcrate::old::*;", vec![], unreadable.clone()),
        ("brace before old glob", "use{crate::old::*};", vec![], unreadable),
        ("named by its C2 names", "use crate::a::r;", vec!["receipt"], picked("crate::a", &["r"])),
        ("in its code", "use crate::old::{ledger, receipt};", vec![], picked("crate::old", &["ledger", "receipt"])),
        ("named only in a trailing comment", "use crate::a::ledger; // receipt", vec![], Ok(vec![])),
        ("a glob of the old module", "use crate::old::*;", vec![], glob.clone()),
        ("a nested glob of the old module", "use crate::{old::{*}};", vec![], glob),
        ("an unrelated import", "use crate::a::receipts;", vec![], Ok(vec![])),
    ];
    let failures: Vec<String> = (rows.into_iter())
        .filter_map(|(name, text, names, expected)| {
            let names = names.into_iter().map(str::to_string).collect();
            let import = ImportLine { line: 7, text: text.to_string(), names, from: None };
            let answer = rust_read_touching(&["receipt".to_string()], "crate::old", &[import]);
            (answer != expected).then(|| format!("row {name:?}: {answer:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
