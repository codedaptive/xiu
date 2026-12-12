use crate::fake_ting::FakeTing;
use std::cell::RefCell;
use ting::{ChangedAnswer, ParseCheckAnswer, TingError};

impl FakeTing {
    /// A Ting that answers part A or not, gives `check` to every parse check, and answers `changed` with an empty
    /// accepted list and no refusals; `symbol` is not available.
    pub(crate) fn checking(answers_a: bool, check: Result<ParseCheckAnswer, TingError>) -> Self {
        Self {
            answers_a,
            symbol: Err(TingError::NotAvailable),
            check,
            changed: Ok(ChangedAnswer { accepted: Vec::new(), refused: Vec::new() }),
            calls: RefCell::new(Vec::new()),
        }
    }
}
