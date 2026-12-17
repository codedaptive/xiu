use std::path::{Path, PathBuf};

pub fn state_dir(home: &Path) -> PathBuf {
    home.join(".local/state/ccting")
}
