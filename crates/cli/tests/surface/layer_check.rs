// codechi:test zit
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const CRATES: &[(&str, &[&str])] = &[
    ("files", &[]),
    ("ting", &[]),
    ("edits", &["files", "ting"]),
    ("refactor", &["edits", "ting"]),
    ("cli", &["edits", "files", "refactor", "ting"]),
];
const ALLOWED: &[(&str, &str)] = &[
    ("crates/cli/src/exit_after.rs", "std::process"),
    ("crates/cli/src/savings/append_savings_log.rs", "std::fs"),
    ("crates/cli/src/moot/find_mootx01.rs", "std::env"),
    ("crates/cli/src/moot/moot_after_call.rs", "std::fs"),
    ("crates/cli/src/moot/process_moot_runner.rs", "std::process"),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn dependency_section(header: &str) -> Option<Option<&str>> {
    let parts: Vec<_> = header.split('.').map(str::trim).collect();
    let index = parts.iter().position(|part| matches!(*part, "dependencies" | "dev-dependencies" | "build-dependencies"))?;
    Some(parts.get(index + 1).copied())
}

#[test]
fn dependencies() {
    let crates_dir = root().join("crates");
    let mut breaches = BTreeSet::new();
    for entry in fs::read_dir(&crates_dir).unwrap() {
        let entry = entry.unwrap();
        if !entry.file_type().unwrap().is_dir() { continue; }
        let name = entry.file_name().into_string().unwrap();
        let Some((_, allowed)) = CRATES.iter().find(|(crate_name, _)| *crate_name == name) else {
            breaches.insert(format!("unknown crate: {name}"));
            continue;
        };
        let manifest = fs::read_to_string(entry.path().join("Cargo.toml")).unwrap();
        breaches.extend(manifest_breaches(&name, allowed, &manifest));
    }
    assert!(breaches.is_empty(), "disallowed dependencies or crates: {breaches:#?}");
}

fn breach(name: &str, dep: &str, allowed: &[&str]) -> Option<String> {
    (dep != name && CRATES.iter().any(|(known, _)| *known == dep) && !allowed.contains(&dep))
        .then(|| format!("{name} -> {dep}"))
}

fn package(field: &str) -> Option<&str> {
    let (key, value) = field.split_once('=')?;
    let last = key.rsplit('.').next().unwrap().trim().trim_matches(['\'', '"']);
    (last == "package").then(|| value.trim())
}

fn manifest_breaches(name: &str, allowed: &[&str], manifest: &str) -> BTreeSet<String> {
    let mut breaches = BTreeSet::new();
    let mut section = None;
    for line in manifest.lines() {
        let line = line.split('#').next().unwrap().trim();
        let dep = if line.starts_with('[') {
            section = dependency_section(line.trim_matches(['[', ']']));
            section.flatten()
        } else {
            match section {
                Some(None) => package(line).or_else(|| line.split_once('=').map(|(key, value)| {
                    value.trim().trim_matches(['{', '}']).split(',').find_map(package)
                        .unwrap_or_else(|| key.split('.').next().unwrap().trim())
                })),
                Some(Some(_)) => package(line),
                None => None,
            }
        };
        if let Some(dep) = dep {
            breaches.extend(breach(name, dep.trim_matches(['\'', '"']), allowed));
        }
    }
    breaches
}

#[test]
fn manifest_rows() {
    let rows: &[(&str, &str, &[&str], &str, &[&str])] = &[
        ("plain", "files", &[], "[dependencies]\nedits = { path = \"../edits\" }\n", &["files -> edits"]),
        ("allowed", "edits", &["files", "ting"], "[dependencies]\nfiles = { path = \"../files\" }\n", &[]),
        ("table form", "files", &[], "[dependencies.refactor]\npath = \"../refactor\"\n", &["files -> refactor"]),
        ("renamed inline", "files", &[], "[dependencies]\nx = { package = \"edits\", path = \"../edits\" }\n", &["files -> edits"]),
        ("renamed table", "files", &[], "[dependencies.x]\npackage = \"edits\"\npath = \"../edits\"\n", &["files -> edits"]),
        ("renamed dotted", "files", &[], "[dependencies]\nx.package = \"edits\"\nx.path = \"../edits\"\n", &["files -> edits"]),
        ("renamed quoted key", "files", &[], "[dependencies]\nx = { \"package\" = \"edits\" }\n", &["files -> edits"]),
        ("commented header", "files", &[], "[dependencies] # x\nedits = { path = \"../edits\" }\n", &["files -> edits"]),
        ("commented table header", "files", &[], "[dependencies.edits] # x\npath = \"../edits\"\n", &["files -> edits"]),
        ("commented-out line", "files", &[], "[dependencies]\n# edits = { path = \"../edits\" }\n", &[]),
        ("not a dependency section", "files", &[], "[package]\nname = \"edits\"\n", &[]),
    ];
    let failed: Vec<_> = rows
        .iter()
        .filter(|(_, name, allowed, manifest, expected)| {
            manifest_breaches(name, allowed, manifest) != expected.iter().map(|s| s.to_string()).collect()
        })
        .map(|row| row.0)
        .collect();
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

fn tokens(source: &str) -> Vec<&str> {
    let mut result = Vec::new();
    let mut start = None;
    for (i, ch) in source.char_indices() {
        if ch.is_alphanumeric() || ch == '_' {
            start.get_or_insert(i);
        } else {
            if let Some(begin) = start.take() { result.push(&source[begin..i]); }
            if !ch.is_whitespace() { result.push(&source[i..i + ch.len_utf8()]); }
        }
    }
    if let Some(begin) = start { result.push(&source[begin..]); }
    result
}

fn modules(source: &str) -> BTreeSet<&'static str> {
    let tokens = tokens(source);
    let mut found = BTreeSet::new();
    for i in 0..tokens.len() {
        match &tokens[i..] {
            ["std", "as", ..] => found.extend(module_name("*")),
            ["std", ":", ":", "{", rest @ ..] => brace_modules(rest, &mut found),
            ["std", ":", ":", name, ..] => found.extend(module_name(name)),
            _ => {}
        }
    }
    found
}

fn brace_modules(tokens: &[&str], found: &mut BTreeSet<&'static str>) {
    let mut depth = 1;
    let mut item = true;
    for token in tokens {
        match *token {
            "{" => depth += 1,
            "}" if depth == 1 => break,
            "}" => depth -= 1,
            "," if depth == 1 => item = true,
            name if depth == 1 && item => {
                found.extend(module_name(name));
                item = false;
            }
            _ => {}
        }
    }
}

#[test]
fn module_rows() {
    let rows: &[(&str, &str, &[&str])] = &[
        ("fs", "use std::fs;", &["std::fs"]),
        ("braces", "use std::{env, process::Command};", &["std::env", "std::process"]),
        ("collections", "use std::collections::BTreeSet;", &[]),
        ("glob", "use std::*;", &["std::env", "std::fs", "std::process"]),
        ("alias", "use std as s;", &["std::env", "std::fs", "std::process"]),
        ("glob in braces", "use std::{*};", &["std::env", "std::fs", "std::process"]),
    ];
    let failed: Vec<_> = rows
        .iter()
        .filter(|(_, source, expected)| modules(source) != expected.iter().copied().collect())
        .map(|row| row.0)
        .collect();
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

fn module_name(name: &str) -> &'static [&'static str] {
    match name {
        "fs" => &["std::fs"],
        "process" => &["std::process"],
        "env" => &["std::env"],
        "*" => &["std::env", "std::fs", "std::process"],
        _ => &[],
    }
}

fn scan(dir: &Path, root: &Path, found: &mut BTreeSet<(String, &'static str)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            scan(&path, root, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let relative = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            if relative == "crates/cli/src/main.rs" { continue; }
            for module in modules(&fs::read_to_string(&path).unwrap()) {
                found.insert((relative.clone(), module));
            }
        }
    }
}

#[test]
fn std_calls() {
    let root = root();
    let mut found = BTreeSet::new();
    for name in ["edits", "refactor", "cli"] {
        scan(&root.join("crates").join(name).join("src"), &root, &mut found);
    }
    assert_eq!(ALLOWED.len(), 5, "allowlist only shrinks; lower this count when an entry is removed");
    let allowed: BTreeSet<_> = ALLOWED.iter().map(|(path, module)| (path.to_string(), *module)).collect();
    let new: Vec<_> = found.difference(&allowed).collect();
    let stale: Vec<_> = allowed.difference(&found).collect();
    assert!(new.is_empty() && stale.is_empty(), "new breach: {new:#?}\nno longer needed: remove it: {stale:#?}");
}
