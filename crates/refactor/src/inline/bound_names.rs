use super::language::Language;
use super::python_bound_names::python_bound_names;
use super::rust_bound_names::rust_bound_names;

pub(super) fn bound_names(text: &str, language: Language, module_items: bool) -> Result<Vec<String>, String> {
    match language {
        Language::Rust => rust_bound_names(text, module_items),
        Language::Python => python_bound_names(text, module_items),
    }
}
