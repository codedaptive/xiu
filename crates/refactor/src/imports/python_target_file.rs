// The Python target writer: a new file's lines and whether it needs an __init__.py.

use super::{TargetFacts, TargetFile};

/// What creating a Python target file needs: its lines, the import lines given, in order; and an empty
/// `__init__.py` only when the target folder lacks one and its sibling folders have them.
pub(crate) fn python_target_file(facts: &TargetFacts<'_>) -> TargetFile {
    TargetFile::Python {
        lines: facts.header_lines.to_vec(),
        init_file: !facts.folder_has_init && facts.siblings_have_init,
    }
}
