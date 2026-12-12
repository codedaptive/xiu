use crate::fake_ting::FakeTing;
use ting::ParseCheckAnswer;

impl FakeTing {
    /// A Ting that answers part A, finds every content parses, and answers `changed` with an empty accepted list
    /// and no refusals; `symbol` is not available.
    pub(crate) fn parses() -> Self {
        Self::checking(true, Ok(ParseCheckAnswer::Parses))
    }
}
