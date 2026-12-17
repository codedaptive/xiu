use super::state_dir::state_dir;
use std::path::Path;
use std::process::Command;

pub fn scratch_env(cmd: &mut Command, home: &Path) {
    for key in ["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"] {
        cmd.env(key, home);
    }
    cmd.env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_STATE_HOME", home.join(".local/state"))
        .env("XDG_DATA_HOME", home.join(".local/share"))
        .env("XDG_CACHE_HOME", home.join(".cache"))
        .env("CCTING_STATE_DIR", state_dir(home));
}
