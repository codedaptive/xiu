// codechi:test zut
use super::moot_days_path;
use std::path::PathBuf;

#[test]
fn marker_beside_savings_log() {
    assert_eq!(moot_days_path(&|_| None), None);
    assert_eq!(moot_days_path(&|key| (key == "HOME").then(|| "home".into())),
        Some(PathBuf::from("home/.local/state/ccxiu/moot-days")));
}
