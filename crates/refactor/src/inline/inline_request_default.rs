use ting::{InlineVerdict, RefusalReason};
use super::InlineRequest;

impl Default for InlineRequest {
    fn default() -> Self {
        Self {
            name: String::new(),
            language: String::new(),
            verdict: InlineVerdict::Refused { reason: RefusalReason::Other(String::new()) },
            definition_path: String::new(),
            files: Vec::new(),
            delete: None,
            definition_source: String::new(),
        }
    }
}
