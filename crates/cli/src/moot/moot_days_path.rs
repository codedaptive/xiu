use crate::savings::savings_paths;
use std::path::PathBuf;

pub fn moot_days_path(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    Some(savings_paths(env)?.1.with_file_name("moot-days"))
}
