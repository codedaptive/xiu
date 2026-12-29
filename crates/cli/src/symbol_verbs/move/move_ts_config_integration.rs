// codechi:test zit
use super::{move_ting_answers, plan_move_files, read_move_files};
use crate::answer::Outcome;
use crate::exit::exit_code_for;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use ting::{Completeness, FakeTing, FileImports, FileModulePath, FileSymbols, ImportLine, ImportsAnswer,
    ModulePathAnswer, PlaceKind, ReferencePlace, ReferencesAnswer, SymbolPlace, SymbolsInAnswer};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Scratch(PathBuf);

#[cfg(unix)]
struct RestorePermissions(PathBuf, fs::Permissions);

#[cfg(unix)]
impl Drop for RestorePermissions {
    fn drop(&mut self) { fs::set_permissions(&self.0, self.1.clone()).unwrap(); }
}

impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("ccxiu-move-ts-{}-{}", std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            let kind = entry.file_type().unwrap();
            if kind.is_dir() { visit(root, &path, out); }
            else if kind.is_symlink() {
                out.insert(path.strip_prefix(root).unwrap().into(), fs::read_link(&path).unwrap().to_string_lossy().as_bytes().into());
            } else { out.insert(path.strip_prefix(root).unwrap().into(), fs::read(&path).unwrap()); }
        }
    }
    let mut out = BTreeMap::new();
    visit(root, root, &mut out);
    out
}

struct Row {
    language: &'static str,
    configs: &'static [(&'static str, &'static str)],
    links: &'static [(&'static str, &'static str)],
    first_other: &'static str,
    second_other: &'static str,
    extra: &'static str,
    result: Result<(&'static str, &'static str), (&'static str, &'static str)>,
    unreadable: bool,
    first_form: &'static str,
    policy_config: Option<&'static str>,
    expected_key: Option<&'static str>,
}

fn check(row: Row) {
    let scratch = Scratch::new();
    let (source_path, target) = if row.language == "tsx" {
        ("src/old.tsx", "src/new/index.tsx")
    } else { ("src/old.ts", "src/new/index.ts") };
    let source_text = "export function f() {}\n";
    let target_text = "export const value = 1;\n";
    let first_use = if row.first_form == "import { f }" { "f();\n" } else { "" };
    let first = format!("{} from './old';\nimport '{}';\n{first_use}", row.first_form, row.first_other);
    let second = format!("import {{ f }} from '../old';\nimport '{}';\n{}f();\n", row.second_other, row.extra);
    let files = [(source_path, "src/old", source_text), (target, "src/new/index", target_text),
        ("src/consumer.ts", "src/consumer", first.as_str()),
        ("src/folder/index.ts", "src/folder/index", second.as_str())];
    for (path, _, text) in files { scratch.write(path, text); }
    for (path, text) in row.configs { scratch.write(path, text); }
    if let Some(config) = row.policy_config { scratch.write("home/.config/ccxiu/config.toml", config); }
    let home = scratch.0.join("home").to_string_lossy().into_owned();
    let env = |key: &str| match key {
        "HOME" | "USERPROFILE" => Some(home.clone()),
        _ => None,
    };
    #[cfg(unix)]
    for (path, target) in row.links {
        std::os::unix::fs::symlink(target, scratch.0.join(path)).unwrap();
    }
    #[cfg(windows)]
    for (path, target) in row.links {
        std::os::windows::fs::symlink_file(target, scratch.0.join(path))
            .expect("creating file symlinks requires Windows Developer Mode or symlink privileges");
    }
    let before = snapshot(&scratch.0);
    #[cfg(unix)]
    let denial = if row.unreadable {
        use std::os::unix::fs::PermissionsExt;
        let path = scratch.0.join("src/tsconfig.json");
        let restore = RestorePermissions(path.clone(), fs::metadata(&path).unwrap().permissions());
        fs::set_permissions(&path, fs::Permissions::from_mode(0o0)).unwrap();
        assert!(fs::metadata(&path).is_ok(), "mode-zero config metadata must remain available");
        assert_eq!(fs::read(&path).expect_err("mode-zero test requires an unprivileged user").kind(),
            std::io::ErrorKind::PermissionDenied, "mode-zero test requires PermissionDenied");
        Some(restore)
    } else { None };
    #[cfg(windows)]
    let denial = if row.unreadable {
        use std::os::windows::fs::OpenOptionsExt;
        let path = scratch.0.join("src/tsconfig.json");
        let handle = fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap();
        assert!(fs::metadata(&path).is_ok(), "locked config metadata must remain available");
        assert_eq!(fs::read(&path).expect_err("exclusive handle must deny reads").raw_os_error(),
            Some(32), "locked config read must fail with ERROR_SHARING_VIOLATION");
        Some(handle)
    } else { None };
    let source = SymbolPlace { id: format!("{source_path}::f"), name: "f".into(), kind: "function".into(),
        file: source_path.into(), start_line: 1, end_line: 1, start_byte: 0,
        end_byte: u64::try_from(source_text.trim_end().len()).unwrap(), hash: files::hash_bytes(source_text.as_bytes()) };
    let mut fake = FakeTing::default();
    let mut refs = ReferencesAnswer { id: source.id.clone(), places: vec![], files: vec![],
        completeness: Completeness { complete: true, reasons: vec![] } };
    for (path, module, text) in files {
        let hash = files::hash_bytes(text.as_bytes());
        fake.module_paths.insert((path.into(), row.language.into()), Ok(ModulePathAnswer::Found(FileModulePath {
            file: path.into(), hash: Some(hash.clone()), language: row.language.into(),
            module_path: Some(module.into()), ..Default::default()
        })));
        let imports = if path == "src/consumer.ts" || path == "src/folder/index.ts" {
            let (old, other) = if path == "src/consumer.ts" { ("./old", row.first_other) }
                else { ("../old", row.second_other) };
            let mut imports = vec![
                ImportLine { line: 1, text: format!("{} from '{old}';", if path == "src/consumer.ts" { row.first_form } else { "import { f }" }), names: vec!["f".into()], from: Some(old.into()) },
                ImportLine { line: 2, text: format!("import '{other}';"), names: vec![], from: Some(other.into()) },
            ];
            if path == "src/folder/index.ts" && !row.extra.is_empty() {
                imports.push(ImportLine { line: 3, text: "import '../extra';".into(), names: vec![], from: Some("../extra".into()) });
            }
            let use_line = if path == "src/folder/index.ts" && !row.extra.is_empty() { 4 } else { 3 };
            let col = if path == "src/consumer.ts" { u32::try_from(row.first_form.find("f ").unwrap()).unwrap() } else { 9 };
            refs.places.push(ReferencePlace { file: path.into(), line: 1, col, end_col: col + 1, kind: PlaceKind::Import, verified: true });
            if path != "src/consumer.ts" || !first_use.is_empty() {
                refs.places.push(ReferencePlace { file: path.into(), line: use_line, col: 0, end_col: 1, kind: PlaceKind::Use, verified: true });
            }
            imports
        } else { vec![] };
        fake.imports.insert(path.into(), Ok(ImportsAnswer::Found(FileImports {
            file: path.into(), hash: Some(hash.clone()), imports, not_indexed: None, files: None,
        })));
        if path == source_path || path == target {
            fake.symbols_in.insert(path.into(), Ok(SymbolsInAnswer::Found(FileSymbols {
                file: path.into(), hash, symbols: vec![],
            })));
        }
    }
    let answers = move_ting_answers(&scratch.0, &fake, &source, target, row.language, &refs).unwrap();
    let result = read_move_files(&files::RealDisk, &scratch.0, None, &[], &answers, &refs)
        .and_then(|contents| plan_move_files(&contents, &answers, &refs, &env, &fake));
    #[cfg(any(unix, windows))]
    drop(denial);
    match row.result {
        Ok((one, two)) => {
            assert!(result.is_ok(), "expected a move plan, got {:?}", result.as_ref().err());
            let writes = result.unwrap();
            let written = |path: &str| &writes.iter().find(|write| write.0 == path).unwrap().3;
            assert_eq!(written(source_path), b"");
            assert_eq!(written(target), b"export const value = 1;\n\nexport function f() {}\n");
            assert_eq!(written("src/consumer.ts"), format!("{} from '{one}';\nimport '{}';\n{first_use}", row.first_form, row.first_other).as_bytes());
            assert_eq!(written("src/folder/index.ts"), format!("import {{ f }} from '{two}';\nimport '{}';\n{}f();\n", row.second_other, row.extra).as_bytes());
        }
        Err((file, reason)) => {
            let answer = result.unwrap_err();
            assert_eq!(answer.outcome, Outcome::Refused);
            assert_eq!(exit_code_for(answer.outcome).number(), 1);
            let message = answer.reason.unwrap();
            assert!(message.contains(file), "{message}");
            assert!(message.contains(reason), "{message}");
            for key in ["ts_allow_aliases", "ts_allow_reexports", "ts_allow_type_imports"] {
                assert_eq!(message.contains(key), row.expected_key == Some(key), "{message}");
            }
            if row.expected_key.is_some() {
                assert!(message.contains("true"), "{message}");
                assert!(message.contains(".config/ccxiu/config.toml"), "{message}");
            }
        }
    }
    assert_eq!(snapshot(&scratch.0), before);
}

macro_rules! row {
    ($name:ident, $language:expr, $configs:expr, $first:expr, $second:expr, $extra:expr, $result:expr) => {
        #[test]
        fn $name() { check(Row { language: $language, configs: $configs, links: &[], first_other: $first,
            second_other: $second, extra: $extra, result: $result, unreadable: false,
            first_form: "import { f }", policy_config: None, expected_key: None }); }
    };
}

row!(node16, "typescript", &[("src/tsconfig.json", r#"{"compilerOptions":{"moduleResolution":"node16"}}"#)], "./other", "../other", "", Ok(("./new/index.js", "../new/index.js")));
row!(nodenext_tsx, "tsx", &[("src/tsconfig.json", r#"{"compilerOptions":{"module":"nodenext"}}"#)], "./other", "../other", "", Ok(("./new/index.js", "../new/index.js")));
row!(node18, "typescript", &[("src/tsconfig.json", r#"{"compilerOptions":{"moduleResolution":"node18"}}"#)], "./other", "../other", "", Ok(("./new/index.js", "../new/index.js")));
row!(node20, "typescript", &[("src/tsconfig.json", r#"{"compilerOptions":{"moduleResolution":"node20"}}"#)], "./other", "../other", "", Ok(("./new/index.js", "../new/index.js")));
row!(bundler_folder, "typescript", &[("src/tsconfig.json", r#"{"compilerOptions":{"moduleResolution":"bundler"}}"#)], "./folder", "../other", "", Ok(("./new", "../new/index")));
row!(node10_folder, "typescript", &[("src/tsconfig.json", r#"{"compilerOptions":{"moduleResolution":"node10"}}"#)], "./folder", "../other", "", Ok(("./new", "../new/index")));
row!(no_config, "typescript", &[], "./folder", "../other", "", Ok(("./new/index", "../new/index")));
row!(unknown_mode, "typescript", &[("src/tsconfig.json", r#"{"compilerOptions":{"moduleResolution":"classic"}}"#)], "./folder", "../other", "", Ok(("./new/index", "../new/index")));
row!(source_and_emitted_styles, "tsx", &[], "./other.js", "../other.tsx", "", Ok(("./new/index.js", "../new/index.tsx")));
row!(inherited_mode, "typescript", &[("src/tsconfig.json", r#"{"extends":"../base.json"}"#), ("base.json", r#"{"compilerOptions":{"moduleResolution":"node16"}}"#)], "./other", "../other", "", Ok(("./new/index.js", "../new/index.js")));
row!(nearest_per_importer, "typescript", &[("src/tsconfig.json", r#"{"compilerOptions":{"moduleResolution":"node16"}}"#), ("src/folder/tsconfig.json", r#"{"compilerOptions":{"moduleResolution":"classic"}}"#)], "./other", "../other", "", Ok(("./new/index.js", "../new/index")));
row!(resolution_precedes_module, "typescript", &[("src/tsconfig.json", r#"{"compilerOptions":{"moduleResolution":"classic","module":"nodenext"}}"#)], "./other", "../other", "", Ok(("./new/index", "../new/index")));
row!(mixed_extensions_refused, "typescript", &[], "./other", "../other.js", "import '../extra';\n", Err(("src/folder/index.ts", "ambiguous relative import extensions")));
row!(package_extends_refused, "typescript", &[("src/tsconfig.json", r#"{"extends":"shared-config"}"#)], "./other", "../other", "", Err(("src/tsconfig.json", "shared-config")));
row!(cyclic_extends_refused, "typescript", &[("src/tsconfig.json", r#"{"extends":"../base.json"}"#), ("base.json", r#"{"extends":"./src/tsconfig.json"}"#)], "./other", "../other", "", Err(("base.json", "cycle")));
row!(root_escape_refused, "typescript", &[("src/tsconfig.json", r#"{"extends":"../../outside.json"}"#)], "./other", "../other", "", Err(("src/tsconfig.json", "root")));
row!(malformed_inherited_refused, "typescript", &[("src/tsconfig.json", r#"{"extends":"../base.json"}"#), ("base.json", "{ invalid }")], "./other", "../other", "", Err(("base.json", "not a strict JSON object")));

macro_rules! policy_row {
    ($name:ident, $form:expr, $config:expr, $result:expr, $key:expr) => {
        #[test]
        fn $name() {
            check(Row { language: "typescript", configs: &[], links: &[], first_other: "./other",
                second_other: "../other", extra: "", result: $result, unreadable: false,
                first_form: $form, policy_config: $config, expected_key: $key });
        }
    };
}

policy_row!(policy_alias_false, "import { f as g }", Some("ts_allow_aliases = false"), Err(("src/consumer.ts", "alias disabled")), Some("ts_allow_aliases"));
policy_row!(policy_alias_true, "import { f as g }", Some("ts_allow_aliases = true\nts_allow_reexports = false\nts_allow_type_imports = false"), Ok(("./new/index", "../new/index")), None);
policy_row!(policy_alias_absent, "import { f as g }", None, Ok(("./new/index", "../new/index")), None);
policy_row!(policy_reexport_false, "export { f }", Some("ts_allow_reexports = false"), Err(("src/consumer.ts", "re-export disabled")), Some("ts_allow_reexports"));
policy_row!(policy_reexport_true, "export { f }", Some("ts_allow_reexports = true\nts_allow_aliases = false\nts_allow_type_imports = false"), Ok(("./new/index", "../new/index")), None);
policy_row!(policy_reexport_absent, "export { f }", None, Ok(("./new/index", "../new/index")), None);
policy_row!(policy_type_false, "import type { f }", Some("ts_allow_type_imports = false"), Err(("src/consumer.ts", "type import disabled")), Some("ts_allow_type_imports"));
policy_row!(policy_type_true, "import type { f }", Some("ts_allow_type_imports = true\nts_allow_aliases = false\nts_allow_reexports = false"), Ok(("./new/index", "../new/index")), None);
policy_row!(policy_type_absent, "import type { f }", None, Ok(("./new/index", "../new/index")), None);
policy_row!(policy_precedence_reexport, "export type { f as g }", Some("ts_allow_reexports = false\nts_allow_aliases = false\nts_allow_type_imports = false"), Err(("src/consumer.ts", "re-export disabled")), Some("ts_allow_reexports"));
policy_row!(policy_precedence_alias, "export type { f as g }", Some("ts_allow_reexports = true\nts_allow_aliases = false\nts_allow_type_imports = false"), Err(("src/consumer.ts", "alias disabled")), Some("ts_allow_aliases"));
policy_row!(policy_precedence_type, "export type { f as g }", Some("ts_allow_reexports = true\nts_allow_aliases = true\nts_allow_type_imports = false"), Err(("src/consumer.ts", "type import disabled")), Some("ts_allow_type_imports"));

#[cfg(any(unix, windows))]
macro_rules! symlink_row {
    ($name:ident, $configs:expr, $links:expr, $file:expr) => {
        #[test]
        fn $name() { check(Row { language: "typescript", configs: $configs, links: $links,
            first_other: "./other", second_other: "../other", extra: "",
            result: Err(($file, "symlink")), unreadable: false, first_form: "import { f }",
            policy_config: None, expected_key: None }); }
    };
}

#[cfg(any(unix, windows))]
symlink_row!(symlink_tsconfig_refused, &[("src/base.json", "{}")], &[("src/tsconfig.json", "base.json")], "src/tsconfig.json");
#[cfg(any(unix, windows))]
symlink_row!(dangling_tsconfig_refused, &[], &[("src/tsconfig.json", "missing.json")], "src/tsconfig.json");
#[cfg(any(unix, windows))]
symlink_row!(symlink_extends_refused, &[("src/tsconfig.json", r#"{"extends":"./base.json"}"#), ("src/real.json", "{}")], &[("src/base.json", "real.json")], "src/base.json");
#[cfg(any(unix, windows))]
symlink_row!(dangling_extends_refused, &[("src/tsconfig.json", r#"{"extends":"./base.json"}"#)], &[("src/base.json", "missing.json")], "src/base.json");

#[cfg(any(unix, windows))]
#[test]
fn unreadable_config_refused() {
    check(Row { language: "typescript", configs: &[("src/tsconfig.json", "{}")], links: &[], first_other: "./other",
        second_other: "../other", extra: "", result: Err(("src/tsconfig.json", "cannot read")), unreadable: true,
        first_form: "import { f }", policy_config: None, expected_key: None });
}
