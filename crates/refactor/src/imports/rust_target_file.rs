// The Rust target writer: a new file's lines and the mod line that declares it.

use super::mod_line_place::mod_line_place;
use super::mod_visibility::mod_visibility;
use super::{ImportEdit, TargetFacts, TargetFile, TargetRefusal};

/// What creating the Rust file `facts.module` needs: its lines, the `use` lines given and nothing else, and one
/// `InsertAfter` that adds `mod <name>;` to the parent module file, `<name>` being the module path's last `::`
/// segment. The line goes where mod_line_place answers, with the least visibility the references need, as
/// mod_visibility answers. Refused as a crate root when C1's `parent` is null, and as a clash when the parent
/// already declares `mod <name>`.
pub(crate) fn rust_target_file(facts: &TargetFacts<'_>) -> Result<TargetFile, TargetRefusal> {
    let parent = facts.parent.ok_or(TargetRefusal::CrateRoot)?;
    let module = &facts.module.0;
    let name = module.rsplit("::").next().unwrap_or(module);
    let line = mod_line_place(name, facts.parent_lines)?;
    let vis = mod_visibility(parent, facts.crate_name, facts.references);
    Ok(TargetFile::Rust {
        lines: facts.header_lines.to_vec(),
        parent_edit: ImportEdit::InsertAfter { line, text: format!("{vis}mod {name};") },
    })
}
