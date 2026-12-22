use std::io::ErrorKind;
use std::path::Path;

use super::{savings_switch, SavingsConfig};

pub(crate) fn read_savings_config(
    disk: &dyn files::Disk,
    path: &Path,
    warn: &mut dyn FnMut(String),
) -> SavingsConfig {
    let read = match disk.read(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return SavingsConfig::default(),
        Err(error) => Err(error.to_string()),
        Ok(bytes) => String::from_utf8(bytes).map_err(|_| "stream did not contain valid UTF-8".to_string()),
    };
    read.and_then(|text| savings_switch(&text)).unwrap_or_else(|why| {
        warn(format!("ccxiu: ignoring ~/.config/ccxiu/config.toml: {why}"));
        SavingsConfig::default()
    })
}
