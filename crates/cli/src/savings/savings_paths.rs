use std::path::PathBuf;

/// The home folder's variables in the order they are tried: the platform's own first, the other as the fallback.
#[cfg(windows)]
const HOME_VARIABLES: [&str; 2] = ["USERPROFILE", "HOME"];
#[cfg(not(windows))]
const HOME_VARIABLES: [&str; 2] = ["HOME", "USERPROFILE"];

/// The config file and the savings log under the home folder: USERPROFILE on Windows and HOME elsewhere, else the
/// other one, each only when non-empty. None when there is no home folder.
pub fn savings_paths(env: &dyn Fn(&str) -> Option<String>) -> Option<(PathBuf, PathBuf)> {
    let home = HOME_VARIABLES.into_iter().find_map(|name| env(name).filter(|v| !v.is_empty()))?;
    let home = PathBuf::from(home);
    Some((
        home.join(".config").join("ccxiu").join("config.toml"),
        home.join(".local").join("state").join("ccxiu").join("savings.jsonl"),
    ))
}
