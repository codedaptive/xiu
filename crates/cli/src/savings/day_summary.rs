use std::collections::BTreeMap;

#[derive(Debug, Default, PartialEq, Eq, Clone)]
pub struct DaySummary {
    pub calls: BTreeMap<String, u64>,
    pub tokens_saved: u64,
}
