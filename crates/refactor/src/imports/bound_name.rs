// The name a Rust import entry binds.

use super::import_name::ImportName;

/// The name an import entry binds: its alias, else its name.
pub(crate) fn bound_name(name: &ImportName) -> String {
    name.alias.clone().unwrap_or_else(|| name.name.clone())
}
