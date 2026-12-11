use std::cell::RefCell;
use ting::{ChangedAnswer, ParseCheckAnswer, SymbolAnswer, TingError};

/// The unit tests' Ting: whether it answers part A, the `symbol` answer it gives, the parse-check answer it gives,
/// the `changed` answer it gives, and the paths of each `changed` call, in order.
pub(crate) struct FakeTing {
    pub(crate) answers_a: bool,
    pub(crate) symbol: Result<SymbolAnswer, TingError>,
    pub(crate) check: Result<ParseCheckAnswer, TingError>,
    pub(crate) changed: Result<ChangedAnswer, TingError>,
    pub(crate) calls: RefCell<Vec<Vec<String>>>,
}
