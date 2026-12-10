/// Why the symbol-edit planner refused. Each prints as the one-sentence `reason` of a refused answer. The variants
/// stay distinct so the caller maps them: a text mismatch is a refusal, while the two span variants mean Ting's
/// answer is stale for the file on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolRefusal {
    OldSourceNotFound,
    SpanOutsideText,
    SpanMismatch,
}
