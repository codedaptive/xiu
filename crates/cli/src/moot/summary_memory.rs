use super::MootContext;
use crate::savings::DaySummary;
use serde_json::{json, Value};

pub fn summary_memory(day: &str, summary: &DaySummary, context: &MootContext) -> String {
    format!(
        concat!(
            r#"{{"format":1,"tool":"ccxiu","version":{},"time":{},"repository":{},"kind":"summary","#,
            r#""day":{},"calls":{},"tokens_saved":{}}}"#
        ),
        Value::from(env!("CARGO_PKG_VERSION")),
        Value::from(context.time.as_str()),
        Value::from(context.repository.as_str()),
        Value::from(day),
        json!(summary.calls),
        summary.tokens_saved,
    )
}
