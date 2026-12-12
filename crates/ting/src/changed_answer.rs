// Ting's answer to A4 `changed`.
use crate::refused_path::RefusedPath;

/// Ting's answer to `changed` (A4): the paths it will re-read, and those it refused. Keys this type does not
/// name, such as the installed ccting's `changed` count, are ignored.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct ChangedAnswer {
    pub accepted: Vec<String>,
    #[serde(default)]
    pub refused: Vec<RefusedPath>,
}
