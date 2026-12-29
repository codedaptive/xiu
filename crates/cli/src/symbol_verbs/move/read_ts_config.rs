use serde_json::{Map, Value};
use std::io::ErrorKind;
use std::path::Path;

type ConfigFields = (Option<String>, Option<String>, Option<String>);

pub(super) fn read_ts_config(
    disk: &dyn files::Disk, repo: &Path, walls: Option<&str>, path: &str,
) -> Result<Option<ConfigFields>, String> {
    let named = Path::new(path);
    let location = files::resolve_path_on(disk, repo, walls, named, false).map_err(|e| e.to_string())?;
    match disk.symlink_metadata(&location) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
        Ok(entry) if entry.kind == files::EntryKind::Symlink => return Err("is a symlink".into()),
        Ok(_) => {}
    }
    let current = files::read_within(disk, repo, walls, named)
        .map_err(|e| e.to_string())?
        .ok_or("disappeared while being read")?;
    fields(&current.bytes).map(Some)
}

fn fields(bytes: &[u8]) -> Result<ConfigFields, String> {
    let config: Map<String, Value> =
        serde_json::from_slice(bytes).map_err(|e| format!("not a strict JSON object: {e}"))?;
    let none = Map::new();
    let options = match config.get("compilerOptions") {
        None => &none,
        Some(Value::Object(options)) => options,
        Some(_) => return Err("compilerOptions is not an object".into()),
    };
    Ok((string(&config, "extends")?, string(options, "moduleResolution")?, string(options, "module")?))
}

fn string(object: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    match object.get(key) {
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(format!("{key} is not a string")),
    }
}
