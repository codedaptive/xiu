use super::{edit_refusal_answer, not_indexed_answer, Answer, RefusalKind};
use crate::args::Verb;

pub fn symbol_edit_refusal_answer(verb: Verb, symbol: &str, refusal: edits::EditSymbolRefusal) -> Answer {
    let mut answer = edit_refusal_answer(verb, refusal);
    if answer.kind == Some(RefusalKind::NotIndexed) {
        let file = symbol.split_once("::").map_or(symbol, |(file, _)| file);
        answer.next = not_indexed_answer(verb, file).next;
    }
    answer
}
