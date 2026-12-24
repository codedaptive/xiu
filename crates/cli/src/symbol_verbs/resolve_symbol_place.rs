use crate::answer::{symbol_edit_refusal_answer, Answer};
use crate::args::Verb;
use std::path::Path;
use ting::FoundSymbol;

pub fn resolve_symbol_place(
    verb: Verb, ting: &dyn ting::Ting, repo: &Path, symbol: &str,
) -> Result<FoundSymbol, Box<Answer>> {
    edits::resolve_symbol(ting, repo, symbol)
        .map_err(|refusal| Box::new(symbol_edit_refusal_answer(verb, symbol, refusal)))
}
