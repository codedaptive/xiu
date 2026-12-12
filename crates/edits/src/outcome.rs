use serde::Serialize;

/// What a command did, the `outcome` of the answer (SPEC-xiu-surface, Answer). The spec has one enum shared by
/// every verb; `Unavailable` belongs to the symbol commands (Ting not answering), and edit-file and write never
/// produce it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Written,
    Planned,
    Refused,
    Stale,
    Unavailable,
}
