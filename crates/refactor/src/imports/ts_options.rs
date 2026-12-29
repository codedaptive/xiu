pub(super) type ConfigFields = (Option<String>, Option<String>, Option<String>);

pub struct TsOptions<'a> {
    pub read_config: &'a dyn Fn(&str) -> Result<Option<ConfigFields>, String>,
    pub allow_aliases: bool,
    pub allow_reexports: bool,
    pub allow_type_imports: bool,
}
