use super::ModulePath;

pub(crate) fn spelled(module: &ModulePath, module_crate: Option<&str>, file_crate: Option<&str>) -> String {
    let path = module.0.as_str();
    let rest = path.strip_prefix("crate").filter(|rest| rest.is_empty() || rest.starts_with("::"));
    match (module_crate, rest) {
        (Some(lib), Some(rest)) if file_crate != Some(lib) => format!("{lib}{rest}"),
        _ => path.to_string(),
    }
}
