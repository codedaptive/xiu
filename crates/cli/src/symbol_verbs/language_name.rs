use super::source_language;

pub fn language_name(path: &str) -> String {
    source_language(path).map_or_else(|other| other, String::from)
}
