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
