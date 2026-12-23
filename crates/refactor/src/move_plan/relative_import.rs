use crate::imports::{python_from_rest, python_statements, use_rests};
use crate::move_plan::rust_code;
use ting::ImportLine;

pub(crate) fn relative_import(import: &ImportLine) -> bool {
    let text = import.text.trim_start();
    if super::python_import(text) {
        return python_statements(text).into_iter().any(|statement| {
            python_from_rest(statement.trim_start()).is_some_and(|rest| rest.trim_start().starts_with('.'))
        });
    }
    rust_code(text).split(';').flat_map(use_rests).any(relative_path)
}

fn relative_path(rest: &str) -> bool {
    rest.split(['{', ',']).enumerate().any(|(index, piece)| {
        let path = piece.trim();
        match path.split_once("::") {
            Some((first, _)) => matches!(first.trim(), "" | "super" | "self"),
            None => path == "super" || (index == 0 && path == "self"),
        }
    })
}
