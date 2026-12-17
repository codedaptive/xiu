// codechi:test zut
//! KeptOp: each variant's JSON name, in snake_case.

use super::KeptOp;

#[test]
fn kept_op_cases() {
    let cases = [
        (KeptOp::Delete, r#""delete""#),
        (KeptOp::MoveSource, r#""move_source""#),
        (KeptOp::MoveDestination, r#""move_destination""#),
        (KeptOp::Write, r#""write""#),
    ];
    for (op, json) in cases {
        assert_eq!(serde_json::to_string(&op).unwrap(), json, "{op:?}");
    }
}
