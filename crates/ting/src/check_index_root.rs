// Refuses a ccting answer that came from an index other than the repository's own.
use crate::ting_error::TingError;
use std::path::Path;

/// `Ok` when the answer `text` came from the index at `root`, or carries no top-level `indexState` array (an
/// answer that reads no index, such as parse-check's), or is not JSON (`parse_answer` reports that as
/// `Unreadable`). Otherwise `OutsideRepo` naming the first `indexState` entry's folder (empty when none names
/// one). ccting answers from the nearest index at or above `--path`, and an answer's `file` paths are relative
/// to that index's root, so an answer from another root would send a write to the wrong file. Both spellings
/// are compared in their plain Windows form: the verbatim prefix dropped and the drive letter's case ignored.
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

/// `path` without a Windows verbatim prefix (`\\?\UNC\server\share` is `\\server\share`, `\\?\C:\repo` is
/// `C:\repo`) and with an upper-case drive letter. `canonicalize` gives the verbatim form on Windows while
/// ccting may write either; Windows treats drive letters case-insensitively. A path with no verbatim prefix and no
/// leading `<letter>:` comes back unchanged.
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
