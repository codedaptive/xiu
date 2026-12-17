// codechi:test zut
use crate::hash_only::hash_only;
use serde_json::{json, Value};

#[test]
fn hash_only_reads_a_hash_and_refuses_absent() {
    let rows: [(Value, Result<Option<&str>, ()>); 3] =
        [(Value::Null, Ok(None)), (json!("ab12"), Ok(Some("ab12"))), (json!("absent"), Err(()))];
    for (input, want) in rows {
        let got = hash_only(input.clone()).map_err(|_| ());
        assert_eq!(got.as_ref().map(|hash| hash.as_deref()), want.as_ref().map(|hash| *hash), "{input}");
    }
}
