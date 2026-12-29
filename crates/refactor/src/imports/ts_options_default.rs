use super::ts_options::{ConfigFields, TsOptions};

impl Default for TsOptions<'_> {
    fn default() -> Self {
        Self {
            read_config: &no_config,
            allow_aliases: true,
            allow_reexports: true,
            allow_type_imports: true,
        }
    }
}

fn no_config(_: &str) -> Result<Option<ConfigFields>, String> {
    Ok(None)
}
