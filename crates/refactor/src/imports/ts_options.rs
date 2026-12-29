pub(super) type ConfigFields = (Option<String>, Option<String>, Option<String>);

pub struct TsOptions<'a> {
    pub read_config: &'a dyn Fn(&str) -> Result<Option<ConfigFields>, String>,
    pub allow_aliases: bool,
    pub allow_reexports: bool,
    pub allow_type_imports: bool,
}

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
