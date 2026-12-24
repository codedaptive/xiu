use super::form::Form;
use super::python_forms::python_forms;
use super::rust_forms::rust_forms;
use crate::language::Language;

pub(super) fn body_forms(text: &str, language: Language) -> Result<Vec<Form>, String> {
    match language {
        Language::Rust | Language::Swift | Language::TypeScript | Language::Go => rust_forms(text),
        Language::Python => python_forms(text),
    }
}
