// Ting's answer to C3 `inline-check` for one function.
use crate::call_site::CallSite;
use crate::completeness::Completeness;
use crate::file_hash::FileHash;
use crate::inline_verdict::InlineVerdict;

/// Ting's answer to `inline-check` (C3) for one function: its id, the verdict (read from the answer's `inlinable`,
/// `body`, `params` and `reason` keys), its call sites, the hash of each file, and whether the answer is complete
/// (none when Ting leaves it out). Unknown keys are ignored.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct InlineCheckAnswer {
    pub id: String,
    #[serde(flatten)]
    pub verdict: InlineVerdict,
    pub call_sites: Vec<CallSite>,
    pub files: Vec<FileHash>,
    pub completeness: Option<Completeness>,
}
