use std::path::PathBuf;

/// The config file and the savings log under the home folder: HOME, else USERPROFILE (Windows), each only when
/// non-empty. None when there is no home folder.
pub fn savings_paths(env: &dyn Fn(&str) -> Option<String>) -> Option<(PathBuf, PathBuf)> {
    let home = ["HOME", "USERPROFILE"].into_iter().find_map(|name| env(name).filter(|v| !v.is_empty()))?;
    let home = PathBuf::from(home);
    Some((
        home.join(".config").join("ccxiu").join("config.toml"),
        home.join(".local").join("state").join("ccxiu").join("savings.jsonl"),
    ))
}
