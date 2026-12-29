use super::c3_forms::c3_forms;
use super::form::Form;
use super::python_forms::python_forms;
use super::rust_forms::rust_forms;
use super::inline_language::InlineLanguage;

pub(super) fn body_forms(text: &str, language: InlineLanguage) -> Result<Vec<Form>, String> {
    match language {
        InlineLanguage::Rust => rust_forms(text),
        InlineLanguage::Python => python_forms(text),
        InlineLanguage::Go | InlineLanguage::Swift | InlineLanguage::TypeScript => c3_forms(text, language),
    }
}
