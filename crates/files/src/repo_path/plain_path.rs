use std::path::PathBuf;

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
