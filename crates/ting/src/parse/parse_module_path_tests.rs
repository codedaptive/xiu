// codechi:test zut
use crate::file_hash::FileHash;
use crate::file_module_path::FileModulePath;
use crate::module_path_answer::ModulePathAnswer;
use crate::parse::parse_module_path;
use crate::ting_error::TingError;

const H: &str = "cb85d1c511d7115843c83db9891fad4243bd061d4ccf328248783276c1584628";

fn found(file: &str, language: &str, path: Option<&str>, krate: Option<&str>, parent: Option<&str>, files: Option<Vec<FileHash>>) -> ModulePathAnswer {
    ModulePathAnswer::Found(FileModulePath {
        file: file.to_string(),
        hash: Some(H.to_string()),
        language: language.to_string(),
        module_path: path.map(str::to_string),
        crate_name: krate.map(str::to_string),
        parent: parent.map(str::to_string),
        files,
    })
}

fn not_found(file: &str, hash: Option<&str>, language: &str, message: &str) -> ModulePathAnswer {
    ModulePathAnswer::NotFound {
        file: file.to_string(),
        hash: hash.map(str::to_string),
        language: language.to_string(),
        message: message.to_string(),
    }
}

#[test]
fn parse_module_path_rows() {
    let rows: [(&str, String, Option<ModulePathAnswer>); 11] = [
        ("not found without file", r#"{"language":"rust","not_found":"missing"}"#.to_string(), None),
        ("found without file", r#"{"language":"rust","module_path":"crate"}"#.to_string(), None),
        (
            "found Python module",
            format!(r#"{{"file":"pkg/mod.py","hash":"{H}","language":"python","module_path":"pkg.mod"}}"#),
            Some(found("pkg/mod.py", "python", Some("pkg.mod"), None, None, None)),
        ),
        (
            "found lib.rs",
            format!(r#"{{"file":"src/lib.rs","hash":"{H}","language":"rust","module_path":"crate","crate":"fixture","parent":null,"indexState":[]}}"#),
            Some(found("src/lib.rs", "rust", Some("crate"), Some("fixture"), None, None)),
        ),
        (
            "found, with files",
            format!(r#"{{"file":"src/lib.rs","hash":"{H}","language":"rust","module_path":"crate","crate":"fixture","parent":null,"files":[{{"file":"src/lib.rs","hash":"{H}","stale":false}}]}}"#),
            Some(found("src/lib.rs", "rust", Some("crate"), Some("fixture"), None, Some(vec![FileHash { file: "src/lib.rs".to_string(), hash: Some(H.to_string()), stale: false }]))),
        ),
        (
            "found deep leaf",
            format!(r#"{{"file":"src/deep/leaf.rs","hash":"{H}","language":"rust","module_path":"crate::deep::leaf","crate":"fixture","parent":"src/deep.rs"}}"#),
            Some(found("src/deep/leaf.rs", "rust", Some("crate::deep::leaf"), Some("fixture"), Some("src/deep.rs"), None)),
        ),
        (
            "found, module path and crate null",
            format!(r#"{{"file":"src/bin/tool.rs","hash":"{H}","language":"rust","module_path":null,"crate":null,"parent":null}}"#),
            Some(found("src/bin/tool.rs", "rust", None, None, None, None)),
        ),
        (
            "not found, hash null",
            r#"{"file":"nope.rs","hash":null,"language":"rust","module_path":null,"not_found":"nope.rs has no rust module path: no mod declaration reaches it from a crate root."}"#.to_string(),
            Some(not_found("nope.rs", None, "rust", "nope.rs has no rust module path: no mod declaration reaches it from a crate root.")),
        ),
        (
            "not found, indexed as another language",
            format!(r#"{{"file":"src/lib.rs","hash":"{H}","language":"python","module_path":null,"not_found":"src/lib.rs is indexed as rust, not python."}}"#),
            Some(not_found("src/lib.rs", Some(H), "python", "src/lib.rs is indexed as rust, not python.")),
        ),
        (
            "unsupported",
            r#"{"unsupported":"not supported for go yet","indexState":[]}"#.to_string(),
            Some(ModulePathAnswer::Unsupported { reason: "not supported for go yet".to_string() }),
        ),
        ("malformed", r#"{"file":"#.to_string(), None),
    ];
    for (name, text, expected) in rows {
        match (parse_module_path(&text), expected) {
            (Ok(answer), Some(expected)) => assert_eq!(answer, expected, "row {name}"),
            (Err(TingError::Unreadable { .. }), None) => {}
            (other, expected) => panic!("row {name}: got {other:?}, expected {expected:?}"),
        }
    }
}
