// codechi:test zut
//! RecoveryAction: named "undone" in JSON, and read back from that name.

use super::RecoveryAction;

#[test]
fn recovery_action_json() {
    assert_eq!(serde_json::to_string(&RecoveryAction::Undone).unwrap(), r#""undone""#);
    assert_eq!(serde_json::from_str::<RecoveryAction>(r#""undone""#).unwrap(), RecoveryAction::Undone);
}
