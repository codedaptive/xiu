use super::ts_specifier_tests::{input, source};
use super::{ts_import_edits, TsOptions};
use crate::ImportEdit::{self, InsertAfter, Replace};
use ting::ImportLine;

fn edit(text: &str, names: &[&str], options: &TsOptions<'_>) -> Result<Vec<ImportEdit>, String> {
    let source = source();
    let imports = vec![ImportLine {
        line: 1, text: text.into(), names: names.iter().copied().map(String::from).collect(), from: Some("./old".into()),
    }];
    let path = "src/view.tsx";
    ts_import_edits(&input(&source, "src/new.ts", path, imports), path, options)
}

#[test]
fn ts_import_edits_rows() {
    let defaults = TsOptions::default();
    let aliases_off = TsOptions { allow_aliases: false, ..Default::default() };
    let reexports_off = TsOptions { allow_reexports: false, ..Default::default() };
    let types_off = TsOptions { allow_type_imports: false, ..Default::default() };
    for (text, name, options, expected) in [
        ("import { f } from './old';", "f", &defaults, Some("import { f } from './new';")),
        ("import {f as g} from \"./old\"; // ./old", "f as g", &types_off,
            Some("import {f as g} from \"./new\"; // ./old")),
        ("export { f as g } from './old'", "f as g", &defaults, Some("export { f as g } from './new'")),
        ("import type { f } from './old';", "type f", &reexports_off, Some("import type { f } from './new';")),
        ("import { type f } from './old';", "type f", &aliases_off, Some("import { type f } from './new';")),
        ("export type { f as g } from './old';", "type f as g", &defaults,
            Some("export type { f as g } from './new';")),
        ("import { f as g } from './old';", "f as g", &aliases_off, None),
        ("export { f } from './old';", "f", &reexports_off, None),
        ("import type { f } from './old';", "f", &types_off, None),
        ("import { type f as g } from './old';", "type f as g", &types_off, None),
        ("import { g as f } from './old';", "g as f", &defaults, None),
        ("import * as ns from './old';", "* as ns", &defaults, None),
        ("import f = require('./old');", "f", &defaults, None),
        ("import f from './old';", "f", &defaults, None),
        ("import { f } from './old'; run();", "f", &defaults, None),
    ] {
        let result = edit(text, &[name], options);
        match expected {
            Some(text) => assert_eq!(result, Ok(vec![Replace { line: 1, text: text.into() }]), "{text}"),
            None => assert!(result.is_err(), "{text}"),
        }
    }
}

#[test]
fn ts_import_edits_split_only_the_moved_binding() {
    let text = "import { a, type f as g, z as b } from './old'; // keep";
    assert_eq!(edit(text, &["a", "type f as g", "z as b"], &TsOptions::default()), Ok(vec![
        Replace { line: 1, text: "import { a, z as b } from './old'; // keep".into() },
        InsertAfter { line: 1, text: "import { type f as g } from './new';".into() },
    ]));
    let text = "export { f as g, f as h } from './old';";
    assert!(edit(text, &["f as g", "f as h"], &TsOptions::default()).is_err());
}

#[test]
fn ts_import_edits_multiline_replaces_the_specifier_line() {
    let text = "import {\n  f as g,\n} from './old';";
    assert_eq!(edit(text, &["f as g"], &TsOptions::default()), Ok(vec![
        Replace { line: 3, text: "} from './new';".into() },
    ]));
}

#[test]
fn ts_import_edits_adds_an_import_for_a_remaining_source_use() {
    let source = source();
    let path = source.file.as_str();
    let imports = vec![ImportLine {
        line: 1, text: "import './init.js';".into(), names: vec![], from: Some("./init.js".into()),
    }];
    let mut facts = input(&source, "src/new.ts", path, imports);
    facts.contents.insert(path.into(), "import './init.js';\nexport function f() {}\nf();\n".into());
    assert_eq!(ts_import_edits(&facts, path, &TsOptions::default()), Ok(vec![
        InsertAfter { line: 1, text: "import { f } from './new.js';".into() },
    ]));
}
