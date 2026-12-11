use std::path::PathBuf;

/// `path` without Windows' verbatim prefix, when `windows` is true: `\\?\C:\rest` becomes `C:\rest` and
/// `\\?\UNC\server\share\rest` becomes `\\server\share\rest`. Every other path, a path that is not UTF-8 included,
/// is returned as it is, and so is every path when `windows` is false. `std::fs::canonicalize` gives the verbatim
/// form on Windows, which is not what a user types; files canonicalises again whatever it is given, so the plain
/// form is only for what is shown and handed on. A plain path longer than MAX_PATH no longer has the verbatim
/// prefix's exemption from that limit.
pub fn plain_path(path: PathBuf, windows: bool) -> PathBuf {
    if !windows {
        return path;
    }
    path.to_str().and_then(without_verbatim_prefix).unwrap_or(path)
}

fn without_verbatim_prefix(text: &str) -> Option<PathBuf> {
    if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
        return Some(PathBuf::from(format!(r"\\{share}")));
    }
    let rest = text.strip_prefix(r"\\?\")?;
    match rest.as_bytes() {
        [letter, b':', b'\\', ..] if letter.is_ascii_alphabetic() => Some(PathBuf::from(rest)),
        _ => None,
    }
}
