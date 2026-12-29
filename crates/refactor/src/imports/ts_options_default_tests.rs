// codechi:test zut

use super::TsOptions;

#[test]
fn default_answers_no_config_for_every_path_and_allows_each_form() {
    let options = TsOptions::default();
    for path in ["tsconfig.json", "packages/app/tsconfig.json", "configs/base.json", "configs/base", ""] {
        assert_eq!((options.read_config)(path), Ok(None), "{path}");
    }
    assert!(options.allow_aliases);
    assert!(options.allow_reexports);
    assert!(options.allow_type_imports);
}
