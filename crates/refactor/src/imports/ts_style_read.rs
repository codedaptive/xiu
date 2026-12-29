use super::check_module::check_module;
use super::matches_module::matches_module;
use super::resolve::resolve;
use super::ts_style::Style;
use crate::MoveInput;
use std::collections::BTreeSet;

impl Style {
    pub(super) fn read(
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
}
