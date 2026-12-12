use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::{savings_switch, SavingsConfig};

/// The `savings_line` switch in the config file at `path`. A file that is not there gives the default (unset)
/// silently; a file that cannot be read or does not parse, an unknown key included, gives the default and one
/// warning saying why.
pub(crate) fn read_savings_config(path: &Path, warn: &mut dyn FnMut(String)) -> SavingsConfig {
    let read = match fs::read_to_string(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return SavingsConfig::default(),
        read => read.map_err(|error| error.to_string()),
    };
    read.and_then(|text| savings_switch(&text)).unwrap_or_else(|why| {
        warn(format!("ccxiu: ignoring ~/.config/ccxiu/config.toml: {why}"));
        SavingsConfig::default()
    })
}
