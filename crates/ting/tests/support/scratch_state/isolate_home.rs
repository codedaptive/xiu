use std::ffi::OsString;
use std::path::Path;

pub fn isolate_home(home: &Path) -> Vec<(&'static str, Option<OsString>)> {
    std::fs::create_dir(home).unwrap();
    [
        ("HOME", home.to_path_buf()),
        ("USERPROFILE", home.to_path_buf()),
        ("APPDATA", home.to_path_buf()),
        ("LOCALAPPDATA", home.to_path_buf()),
        ("XDG_CONFIG_HOME", home.join(".config")),
        ("XDG_STATE_HOME", home.join(".local/state")),
        ("XDG_DATA_HOME", home.join(".local/share")),
        ("XDG_CACHE_HOME", home.join(".cache")),
    ]
    .into_iter()
    .map(|(name, value)| {
        let previous = std::env::var_os(name);
        std::env::set_var(name, value);
        (name, previous)
    })
    .collect()
}
