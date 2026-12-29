use super::ts_specifier_tests::{input, source};
use super::{ts_import_edits, TsImportError, TsOptions, TsPolicy};
use crate::ImportEdit::{self, InsertAfter, Replace};
use ting::ImportLine;

const ALLOW_ALL: TsOptions<'static> = TsOptions {
    read_config: &|_| Ok(None),
    allow_aliases: true,
    allow_reexports: true,
    allow_type_imports: true,
};

fn edit(text: &str, names: &[&str], options: &TsOptions<'_>) -> Result<Vec<ImportEdit>, TsImportError> {
    let source = source();
    let imports = vec![ImportLine {
        line: 1, text: text.into(), names: names.iter().copied().map(String::from).collect(), from: Some("./old".into()),
    }];
    let path = "src/view.tsx";
    ts_import_edits(&input(&source, "src/new.ts", path, imports), path, options)
}

#[test]
fn ts_import_edits_rows() {
    let aliases_off = TsOptions { allow_aliases: false, ..ALLOW_ALL };
    let reexports_off = TsOptions { allow_reexports: false, ..ALLOW_ALL };
    let types_off = TsOptions { allow_type_imports: false, ..ALLOW_ALL };
    for (text, name, options, expected) in [
        ("import { f } from './old';", "f", &ALLOW_ALL, "import { f } from './new';"),
        ("import {f as g} from \"./old\"; // ./old", "f as g", &types_off,
            "import {f as g} from \"./new\"; // ./old"),
        ("export { f as g } from './old'", "f as g", &ALLOW_ALL, "export { f as g } from './new'"),
        ("import type { f } from './old';", "type f", &reexports_off, "import type { f } from './new';"),
        ("import { type f } from './old';", "type f", &aliases_off, "import { type f } from './new';"),
        ("export type { f as g } from './old';", "type f as g", &ALLOW_ALL,
            "export type { f as g } from './new';"),
    ] {
        assert_eq!(edit(text, &[name], options), Ok(vec![Replace { line: 1, text: expected.into() }]), "{text}");
    }
}

#[test]
fn ts_import_edits_refusals_carry_the_deciding_policy() {
    let all_off = TsOptions {
        allow_aliases: false, allow_reexports: false, allow_type_imports: false, ..ALLOW_ALL
    };
    let aliases_off = TsOptions { allow_aliases: false, ..ALLOW_ALL };
    let reexports_off = TsOptions { allow_reexports: false, ..ALLOW_ALL };
    let types_off = TsOptions { allow_type_imports: false, ..ALLOW_ALL };
    for (text, names, options, policy, reason) in [
        ("import { f as g } from './old';", &["f as g"][..], &aliases_off, Some(TsPolicy::Alias),
            "line 1: alias disabled"),
        ("export { f } from './old';", &["f"], &reexports_off, Some(TsPolicy::ReExport),
            "line 1: re-export disabled"),
        ("import type { f } from './old';", &["f"], &types_off, Some(TsPolicy::TypeImport),
            "line 1: type import disabled"),
        ("import { type f } from './old';", &["type f"], &types_off, Some(TsPolicy::TypeImport),
            "line 1: type import disabled"),
        ("import { type f as g } from './old';", &["type f as g"], &types_off, Some(TsPolicy::TypeImport),
            "line 1: type import disabled"),
        ("export type { f as g } from './old';", &["f as g"], &all_off, Some(TsPolicy::ReExport),
            "line 1: re-export disabled"),
        ("import type { f as g } from './old';", &["f as g"], &all_off, Some(TsPolicy::Alias),
            "line 1: alias disabled"),
        ("import { g as f } from './old';", &["g as f"], &all_off, None, "line 1: conflicting alias"),
        ("import { g as f } from './old';", &["g as f"], &ALLOW_ALL, None, "line 1: conflicting alias"),
        ("import * as ns from './old';", &["* as ns"], &ALLOW_ALL, None, "line 1: unsupported import from src/old"),
        ("import f = require('./old');", &["f"], &ALLOW_ALL, None, "line 1: expected named bindings"),
        ("import f from './old';", &["f"], &all_off, None, "line 1: expected named bindings"),
        ("import f from './old';", &["f"], &ALLOW_ALL, None, "line 1: expected named bindings"),
        ("import { f } from './old'; run();", &["f"], &ALLOW_ALL, None, "line 1: ambiguous import statement"),
        ("export { f as g, f as h } from './old';", &["f as g", "f as h"], &ALLOW_ALL, None,
            "line 1: ambiguous named binding"),
        ("import { h } from './old';", &["h"], &all_off, None, "no named import of f"),
    ] {
        let expected = TsImportError { policy, reason: reason.into() };
        assert_eq!(edit(text, names, options), Err(expected), "{text}");
    }
}

#[test]
fn ts_import_edits_refuses_a_disabled_type_insertion() {
    let mut source = source();
    source.kind = "interface".into();
    let path = source.file.as_str();
    let facts = input(&source, "src/new.ts", path, vec![]);
    let options = TsOptions { allow_type_imports: false, ..ALLOW_ALL };
    assert_eq!(ts_import_edits(&facts, path, &options), Err(TsImportError {
        policy: Some(TsPolicy::TypeImport), reason: "type import disabled".into(),
    }));
}

#[test]
fn ts_import_edits_split_only_the_moved_binding() {
    let text = "import { a, type f as g, z as b } from './old'; // keep";
    assert_eq!(edit(text, &["a", "type f as g", "z as b"], &ALLOW_ALL), Ok(vec![
        Replace { line: 1, text: "import { a, z as b } from './old'; // keep".into() },
        InsertAfter { line: 1, text: "import { type f as g } from './new';".into() },
    ]));
}

#[test]
fn ts_import_edits_multiline_replaces_the_specifier_line() {
    let text = "import {\n  f as g,\n} from './old';";
    assert_eq!(edit(text, &["f as g"], &ALLOW_ALL), Ok(vec![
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
    assert_eq!(ts_import_edits(&facts, path, &ALLOW_ALL), Ok(vec![
        InsertAfter { line: 1, text: "import { f } from './new.js';".into() },
    ]));
}
