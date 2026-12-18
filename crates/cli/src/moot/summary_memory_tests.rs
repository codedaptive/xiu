// codechi:test zut
use super::{summary_memory, MootContext};
use crate::savings::DaySummary;

#[test]
fn summary_has_only_day_counts_and_common_fields() {
    let context = MootContext { time: "now".into(), repository: "abc".into(), session: Some("omit".into()) };
    let summary = DaySummary { calls: [("write".into(), 3), ("edit".into(), 1)].into(), tokens_saved: 9 };
    assert_eq!(summary_memory("2026-12-01", &summary, &context), concat!(
        r#"{"format":1,"tool":"ccxiu","version":""#, env!("CARGO_PKG_VERSION"),
        r#"","time":"now","repository":"abc","kind":"summary","day":"2026-12-01","#,
        r#""calls":{"edit":1,"write":3},"tokens_saved":9}"#
    ));
}
