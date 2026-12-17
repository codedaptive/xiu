// codechi:test zit
//! Recovered: the JSON shape the cli prints for one recovered batch.

use super::{Recovered, RecoveryAction};
use std::path::PathBuf;

#[test]
fn recovered_json() {
    let recovered = Recovered {
        batch_id: "ab12".to_string(),
        action: RecoveryAction::Undone,
        files: vec![PathBuf::from("one.txt"), PathBuf::from("sub/two.txt")],
    };
    assert_eq!(
        serde_json::to_string(&recovered).unwrap(),
        r#"{"batch_id":"ab12","action":"undone","files":["one.txt","sub/two.txt"]}"#
    );
}
