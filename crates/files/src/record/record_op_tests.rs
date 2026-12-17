// codechi:test zut
//! RecordOp's JSON names: "write", "move", "delete", both ways.

use super::RecordOp;

#[test]
fn record_op_json() {
    let cases = [(RecordOp::Write, "\"write\""), (RecordOp::Move, "\"move\""), (RecordOp::Delete, "\"delete\"")];
    for (op, json) in cases {
        assert_eq!(serde_json::to_string(&op).unwrap(), json, "{op:?}");
        assert_eq!(serde_json::from_str::<RecordOp>(json).unwrap(), op, "{op:?}");
    }
}
