// codechi:test zut
use crate::file_hash::FileHash;
use crate::file_imports::FileImports;
use crate::import_line::ImportLine;
use crate::imports_answer::ImportsAnswer;
use crate::parse::parse_imports;
use crate::ting_error::TingError;

const H: &str = "a4d24cfe58a49216a54e47fec5242b285009f766d16a9713478d4beacf411b81";

fn line(line: u32, text: &str, names: &[&str], from: Option<&str>) -> ImportLine {
    ImportLine {
        line,
        text: text.to_string(),
        names: names.iter().map(|name| name.to_string()).collect(),
        from: from.map(str::to_string),
    }
}

fn found(file: &str, hash: Option<&str>, imports: Vec<ImportLine>, not_indexed: Option<&str>, files: Option<Vec<FileHash>>) -> ImportsAnswer {
    ImportsAnswer::Found(FileImports {
        file: file.to_string(),
        hash: hash.map(str::to_string),
        imports,
        not_indexed: not_indexed.map(str::to_string),
        files,
    })
}

#[test]
fn parse_imports_rows() {
    let rows: [(&str, String, Option<ImportsAnswer>); 17] = [
        (
            "go package, grouped alias, blank and dot imports",
            format!(r#"{{"file":"pkg/item.go","hash":"{H}","stale":false,"imports":[
                {{"line":3,"text":"import \"fmt\"","names":[],"from":"fmt"}},
                {{"line":4,"text":"import (\n\tj \"encoding/json\"\n)","names":["j"],"from":"encoding/json"}},
                {{"line":7,"text":"import _ \"net/http/pprof\"","names":["_"],"from":"net/http/pprof"}},
                {{"line":8,"text":"import . \"math\"","names":["."],"from":"math"}}
            ]}}"#),
            Some(found("pkg/item.go", Some(H), vec![
                line(3, "import \"fmt\"", &[], Some("fmt")),
                line(4, "import (\n\tj \"encoding/json\"\n)", &["j"], Some("encoding/json")),
                line(7, "import _ \"net/http/pprof\"", &["_"], Some("net/http/pprof")),
                line(8, "import . \"math\"", &["."], Some("math")),
            ], None, None)),
        ),
        (
            "swift module and attributed kind import",
            format!(r#"{{"file":"Tests/ItemTests.swift","hash":"{H}","stale":false,"imports":[
                {{"line":1,"text":"import XCTest","names":["XCTest"],"from":null}},
                {{"line":2,"text":"@testable import struct Core.Item","names":["Item"],"from":"Core"}}
            ]}}"#),
            Some(found("Tests/ItemTests.swift", Some(H), vec![
                line(1, "import XCTest", &["XCTest"], None),
                line(2, "@testable import struct Core.Item", &["Item"], Some("Core")),
            ], None, None)),
        ),
        (
            "typescript default, alias, type, side effect and import equals",
            format!(r#"{{"file":"src/app.ts","hash":"{H}","stale":false,"imports":[
                {{"line":1,"text":"import d, {{ b as c }} from './lib';","names":["d","b as c"],"from":"./lib"}},
                {{"line":2,"text":"import type {{ A }} from './types';","names":["type A"],"from":"./types"}},
                {{"line":3,"text":"import 'setup';","names":[],"from":"setup"}},
                {{"line":4,"text":"import x = require('x');","names":["x"],"from":"x"}}
            ]}}"#),
            Some(found("src/app.ts", Some(H), vec![
                line(1, "import d, { b as c } from './lib';", &["d", "b as c"], Some("./lib")),
                line(2, "import type { A } from './types';", &["type A"], Some("./types")),
                line(3, "import 'setup';", &[], Some("setup")),
                line(4, "import x = require('x');", &["x"], Some("x")),
            ], None, None)),
        ),
        (
            "tsx namespace, side effect and re-export",
            format!(r#"{{"file":"ui/App.tsx","hash":"{H}","stale":false,"imports":[
                {{"line":1,"text":"import * as n from '../lib';","names":["* as n"],"from":"../lib"}},
                {{"line":2,"text":"import './theme.css';","names":[],"from":"./theme.css"}},
                {{"line":3,"text":"export {{ View as Panel }} from './views';","names":["View as Panel"],"from":"./views"}}
            ]}}"#),
            Some(found("ui/App.tsx", Some(H), vec![
                line(1, "import * as n from '../lib';", &["* as n"], Some("../lib")),
                line(2, "import './theme.css';", &[], Some("./theme.css")),
                line(3, "export { View as Panel } from './views';", &["View as Panel"], Some("./views")),
            ], None, None)),
        ),
        ("not found without file", r#"{"not_found":"missing"}"#.to_string(), None),
        ("stale without file", format!(r#"{{"stale":true,"hash":"{H}"}}"#), None),
        ("found without imports", format!(r#"{{"file":"a.rs","hash":"{H}"}}"#), None),
        (
            "rust, a path and an empty from",
            format!(r#"{{"file":"src/lib.rs","hash":"{H}","stale":false,"imports":[{{"line":1,"text":"use std::collections::{{HashMap, hash_map::Entry as E}};","names":["HashMap","hash_map::Entry as E"],"from":"std::collections"}},{{"line":2,"text":"use regex;","names":["regex"],"from":""}}],"indexState":[]}}"#),
            Some(found("src/lib.rs", Some(H), vec![
                line(1, "use std::collections::{HashMap, hash_map::Entry as E};", &["HashMap", "hash_map::Entry as E"], Some("std::collections")),
                line(2, "use regex;", &["regex"], Some("")),
            ], None, None)),
        ),
        (
            "python, from null, relative and multi-line",
            format!(r#"{{"file":"pkg/mod.py","hash":"{H}","stale":false,"imports":[{{"line":1,"text":"import os.path, sys as system","names":["os.path","sys as system"],"from":null}},{{"line":2,"text":"from . import x","names":["x"],"from":"."}},{{"line":3,"text":"from os import (\n    path,\n    sep,\n)","names":["path","sep"],"from":"os"}}]}}"#),
            Some(found("pkg/mod.py", Some(H), vec![
                line(1, "import os.path, sys as system", &["os.path", "sys as system"], None),
                line(2, "from . import x", &["x"], Some(".")),
                line(3, "from os import (\n    path,\n    sep,\n)", &["path", "sep"], Some("os")),
            ], None, None)),
        ),
        (
            "not indexed",
            format!(r#"{{"file":"Cargo.toml","hash":"{H}","stale":false,"not_indexed":"Tessera does not index this file: it is not in a language Tessera parses.","imports":[]}}"#),
            Some(found("Cargo.toml", Some(H), vec![], Some("Tessera does not index this file: it is not in a language Tessera parses."), None)),
        ),
        (
            "not on disk, hash null",
            r#"{"file":"nope.rs","hash":null,"stale":false,"imports":[]}"#.to_string(),
            Some(found("nope.rs", None, vec![], None, None)),
        ),
        (
            "stale",
            format!(r#"{{"file":"src/lib.rs","hash":"{H}","stale":true,"indexState":[]}}"#),
            Some(ImportsAnswer::Stale { file: "src/lib.rs".to_string(), hash: Some(H.to_string()) }),
        ),
        (
            "found, with files",
            format!(r#"{{"file":"src/lib.rs","hash":"{H}","stale":false,"imports":[{{"line":2,"text":"use regex;","names":["regex"],"from":""}}],"files":[{{"file":"src/lib.rs","hash":"{H}","stale":false}}]}}"#),
            Some(found(
                "src/lib.rs",
                Some(H),
                vec![line(2, "use regex;", &["regex"], Some(""))],
                None,
                Some(vec![FileHash { file: "src/lib.rs".to_string(), hash: Some(H.to_string()), stale: false }]),
            )),
        ),
        (
            "unsupported language",
            r#"{"unsupported":"not supported for go yet","indexState":[]}"#.to_string(),
            Some(ImportsAnswer::Unsupported { reason: "not supported for go yet".to_string() }),
        ),
        (
            "not found, no hash key (Ting's shape)",
            r#"{"file":"../out.rs","imports":[],"not_found":"No file \"../out.rs\" in /tmp/repo."}"#.to_string(),
            Some(ImportsAnswer::NotFound {
                file: "../out.rs".to_string(),
                hash: None,
                message: "No file \"../out.rs\" in /tmp/repo.".to_string(),
            }),
        ),
        (
            "not found, with a hash",
            format!(r#"{{"file":"dir","hash":"{H}","stale":true,"imports":[],"not_found":"No file \"dir\" in /tmp/repo."}}"#),
            Some(ImportsAnswer::NotFound {
                file: "dir".to_string(),
                hash: Some(H.to_string()),
                message: "No file \"dir\" in /tmp/repo.".to_string(),
            }),
        ),
        ("malformed", r#"{"file":"#.to_string(), None),
    ];
    for (name, text, expected) in rows {
        match (parse_imports(&text), expected) {
            (Ok(answer), Some(expected)) => assert_eq!(answer, expected, "row {name}"),
            (Err(TingError::Unreadable { .. }), None) => {}
            (other, expected) => panic!("row {name}: got {other:?}, expected {expected:?}"),
        }
    }
}
