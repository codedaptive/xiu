use super::check_module::check_module;
use super::resolve::resolve;
use super::ts_style::Style;
use crate::MoveInput;
use std::collections::BTreeSet;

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
