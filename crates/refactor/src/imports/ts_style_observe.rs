use super::folder_of::folder_of;
use super::matches_module::matches_module;
use super::ts_extension::Extension;
use super::ts_style::Style;
use crate::MoveInput;

impl Style {
    pub(super) fn observe(&mut self, input: &MoveInput<'_>, name: &str) {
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
}
