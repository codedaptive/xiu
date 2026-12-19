use crate::ting_error::TingError;
use std::path::Path;

pub(crate) fn check_index_root(text: &str, root: &Path) -> Result<(), TingError> {
    let Ok(answer) = serde_json::from_str::<serde_json::Value>(text) else {
        return Ok(());
    };
    let Some(layers) = answer.get("indexState").and_then(serde_json::Value::as_array) else {
        return Ok(());
    };
    let folders: Vec<&str> =
        layers.iter().filter_map(|layer| layer.get("folder").and_then(serde_json::Value::as_str)).collect();
    let root = plain_windows(&root.to_string_lossy());
    if folders.iter().any(|folder| Path::new(&plain_windows(folder)) == Path::new(&root)) {
        return Ok(());
    }
    Err(TingError::OutsideRepo { index: folders.first().map_or_else(String::new, |folder| (*folder).to_string()) })
}

fn plain_windows(path: &str) -> String {
    let plain = match path.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => path.strip_prefix(r"\\?\").unwrap_or(path).to_string(),
    };
    match plain.as_bytes() {
        [letter, b':', ..] if letter.is_ascii_alphabetic() => {
            format!("{}{}", char::from(letter.to_ascii_uppercase()), &plain[1..])
        }
        _ => plain,
    }
}
