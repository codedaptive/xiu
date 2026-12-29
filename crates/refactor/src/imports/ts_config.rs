use super::TsOptions;
use super::ts_options::ConfigFields;
use std::collections::BTreeSet;

pub(crate) fn ts_config(importer: &str, options: &TsOptions<'_>) -> Result<String, String> {
    let mut folder = importer;
    while !folder.is_empty() {
        folder = folder.rsplit_once('/').map_or("", |(parent, _)| parent);
        let path = if folder.is_empty() {
            "tsconfig.json".to_string()
        } else {
            format!("{folder}/tsconfig.json")
        };
        if let Some(fields) = read(&path, options)? {
            return inherited_mode(path, fields, options);
        }
    }
    Ok(String::new())
}

fn read(path: &str, options: &TsOptions<'_>) -> Result<Option<ConfigFields>, String> {
    (options.read_config)(path).map_err(|error| format!("cannot read {path}: {error}"))
}

fn inherited_mode(
    mut path: String,
    (mut extends, mut resolution, mut module): ConfigFields,
    options: &TsOptions<'_>,
) -> Result<String, String> {
    let mut seen = BTreeSet::from([path.clone()]);
    while let Some(base) = extends {
        let (next, fields) = extended(&path, &base, options)?;
        if !seen.insert(next.clone()) {
            return Err(format!("{path}: extends `{base}` makes a cycle"));
        }
        path = next;
        extends = fields.0;
        resolution = resolution.or(fields.1);
        module = module.or(fields.2);
    }
    Ok(resolution.or(module).unwrap_or_default().to_ascii_lowercase())
}

fn extended(
    config: &str,
    base: &str,
    options: &TsOptions<'_>,
) -> Result<(String, ConfigFields), String> {
    if !(base.starts_with("./") || base.starts_with("../")) {
        return Err(format!("{config}: extends `{base}` is not a relative path"));
    }
    let path = from_root(config, base)?;
    if let Some(fields) = read(&path, options)? {
        return Ok((path, fields));
    }
    if !path.ends_with(".json") {
        let path = format!("{path}.json");
        if let Some(fields) = read(&path, options)? {
            return Ok((path, fields));
        }
    }
    Err(format!("{config}: extends `{base}`, cannot read {path}"))
}

fn from_root(config: &str, relative: &str) -> Result<String, String> {
    let mut parts: Vec<&str> = config.split('/').collect();
    parts.pop();
    for part in relative.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts
                    .pop()
                    .ok_or_else(|| format!("{config}: extends `{relative}` leaves the root"))?;
            }
            name => parts.push(name),
        }
    }
    Ok(parts.join("/"))
}
