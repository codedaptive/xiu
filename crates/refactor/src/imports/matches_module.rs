use super::emitted::emitted;
use super::folder_of::folder_of;
use ting::FileModulePath;

pub(super) fn matches_module(module: &FileModulePath, name: &str) -> bool {
    let Some(path) = module.module_path.as_deref() else { return false };
    let Some(ext) = emitted(&module.file) else { return false };
    path == name || folder_of(path) == Some(name) || name.strip_prefix(path) == Some(ext) || name == module.file
}
