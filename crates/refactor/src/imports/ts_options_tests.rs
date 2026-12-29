use super::TsOptions;

#[test]
fn default_has_no_config_and_allows_each_form() {
    let options = TsOptions::default();
    assert_eq!((options.read_config)("tsconfig.json"), Ok(None));
    assert!(options.allow_aliases);
    assert!(options.allow_reexports);
    assert!(options.allow_type_imports);
}
