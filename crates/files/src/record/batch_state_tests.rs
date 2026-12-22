// codechi:test zut
//! BatchState's JSON names: "pending", "done", both ways.

use super::BatchState;

#[test]
fn batch_state_json() {
    let cases = [(BatchState::Pending, "\"pending\""), (BatchState::Done, "\"done\"")];
    for (state, json) in cases {
        assert_eq!(serde_json::to_string(&state).unwrap(), json, "{state:?}");
        assert_eq!(serde_json::from_str::<BatchState>(json).unwrap(), state, "{state:?}");
    }
}
