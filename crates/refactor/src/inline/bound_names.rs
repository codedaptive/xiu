use super::inline_language::InlineLanguage;
use super::python_bound_names::python_bound_names;
use super::rust_bound_names::rust_bound_names;

pub(super) fn bound_names(text: &str, language: InlineLanguage, module_items: bool) -> Result<Vec<String>, String> {
    match language {
        InlineLanguage::Rust => rust_bound_names(text, module_items),
        InlineLanguage::Python => python_bound_names(text, module_items),
    }
}
