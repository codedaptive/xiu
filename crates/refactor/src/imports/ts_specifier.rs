use crate::MoveInput;
use std::collections::BTreeSet;
use ting::FileModulePath;

pub(crate) fn ts_specifier(
    input: &MoveInput<'_>, path: &str, mode: &str, moved: &BTreeSet<u32>,
) -> Result<String, String> {
    let module = |file: &str| input.modules.get(file).and_then(|m| m.module_path.as_deref())
        .ok_or_else(|| format!("{file}: no module path"));
    let importer = module(path)?;
    let old = module(&input.source.file)?;
    let target = module(input.target)?;
    if target == importer || target == old || target.contains(['\'', '"', '\\', '\n', '\r', '?', '#']) {
        return Err(format!("unsafe target module {target}"));
    }
    let imports = input.imports.get(path).ok_or("missing imports")?;
    let style = Style::read(input, importer, imports, moved)?;
    let mut result = relative(importer, target);
    if matches!(mode, "node10" | "bundler") && style.folder && result.ends_with("/index") {
        result.truncate(result.len() - "index".len());
        if !result.ends_with("./") { result.pop(); }
    } else {
        result.push_str(style.extension(mode, input.target)?);
    }
    check_module(input, &resolve(importer, &result).ok_or("invalid target path")?, input.target)?;
    Ok(result)
}

fn relative(importer: &str, target: &str) -> String {
    let mut source: Vec<_> = importer.split('/').collect();
    source.pop();
    let destination: Vec<_> = target.split('/').collect();
    let common = source.iter().zip(&destination[..destination.len() - 1])
        .take_while(|(left, right)| left == right).count();
    let prefix = if common == source.len() { "./".into() } else { "../".repeat(source.len() - common) };
    prefix + &destination[common..].join("/")
}

fn resolve(importer: &str, from: &str) -> Option<String> {
    if !from.starts_with("./") && !from.starts_with("../") { return None; }
    let mut parts: Vec<_> = importer.split('/').collect();
    parts.pop();
    for part in from.split('/') {
        match part {
            "" | "." => {}
            ".." => { parts.pop()?; }
            name => parts.push(name),
        }
    }
    Some(parts.join("/"))
}

fn emitted(file: &str) -> Option<&'static str> {
    match file.rsplit_once('.')?.1 {
        "ts" | "tsx" => Some(".js"),
        "mts" => Some(".mjs"),
        "cts" => Some(".cjs"),
        _ => None,
    }
}

fn matches_module(module: &FileModulePath, name: &str) -> bool {
    let Some(path) = module.module_path.as_deref() else { return false };
    let Some(ext) = emitted(&module.file) else { return false };
    path == name || folder_of(path) == Some(name) || name.strip_prefix(path) == Some(ext) || name == module.file
}

fn folder_of(module: &str) -> Option<&str> {
    if module == "index" { return Some(""); }
    module.strip_suffix("/index")
}

fn check_module(input: &MoveInput<'_>, name: &str, expected: &str) -> Result<(), String> {
    let mut matches = input.modules.values().filter(|module| matches_module(module, name));
    if matches.next().is_some_and(|module| module.file == expected) && matches.next().is_none() {
        return Ok(());
    }
    Err(format!("{name} does not identify {expected} uniquely"))
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Extension { Emitted, Source, Omitted }

#[derive(Default)]
struct Style {
    folder: bool,
    extensions: BTreeSet<Extension>,
}

impl Style {
    fn read(
        input: &MoveInput<'_>, importer: &str, imports: &[ting::ImportLine], moved: &BTreeSet<u32>,
    ) -> Result<Self, String> {
        let mut style = Self::default();
        for import in imports {
            let resolved = resolve(importer, import.from.as_deref().unwrap_or_default());
            if moved.contains(&import.line) {
                let name = resolved.ok_or_else(|| format!("line {}: not a relative import", import.line))?;
                check_module(input, &name, &input.source.file)?;
                continue;
            }
            let Some(name) = resolved else { continue };
            if matches_module(&input.modules[&input.source.file], &name) && import.text.contains(['*', '=']) {
                return Err(format!("line {}: unsupported import from {name}", import.line));
            }
            style.observe(input, &name);
        }
        Ok(style)
    }

    fn observe(&mut self, input: &MoveInput<'_>, name: &str) {
        let mut matches = input.modules.values().filter(|module| matches_module(module, name));
        if let Some(module) = matches.next() {
            self.folder |= module.module_path.as_deref().and_then(folder_of) == Some(name) && matches.next().is_none();
        }
        let extension = match name.rsplit('/').next().and_then(|leaf| leaf.rsplit_once('.')) {
            Some((_, "js" | "mjs" | "cjs" | "jsx")) => Extension::Emitted,
            Some((_, "ts" | "tsx" | "mts" | "cts")) => Extension::Source,
            Some(_) => return,
            None => Extension::Omitted,
        };
        self.extensions.insert(extension);
    }

    fn extension<'a>(&self, mode: &str, file: &'a str) -> Result<&'a str, String> {
        let js = emitted(file).ok_or_else(|| format!("unsupported target {file}"))?;
        if matches!(mode, "node16" | "node18" | "node20" | "nodenext") { return Ok(js); }
        if self.extensions.len() > 1 { return Err("ambiguous relative import extensions".into()); }
        match self.extensions.first() {
            Some(Extension::Emitted) => Ok(js),
            Some(Extension::Source) => file.rfind('.').map(|at| &file[at..]).ok_or("missing extension".into()),
            _ => Ok(""),
        }
    }
}
