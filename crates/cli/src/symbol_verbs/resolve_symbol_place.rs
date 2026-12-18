use super::lookup_refusal;
use crate::answer::{file_answer, Answer, Outcome, RefusalKind};
use crate::args::Verb;
use edits::TingClient;
use std::path::Path;
use ting::{FoundSymbol, Lookup, SymbolAnswer, TingError};

pub fn resolve_symbol_place(
    verb: Verb, ting: &dyn TingClient, repo: &Path, symbol: &str,
) -> Result<FoundSymbol, Box<Answer>> {
    let (outcome, kind, reason) = match ting.symbol(repo, symbol) {
        Ok(SymbolAnswer::Found(found)) => return Ok(found),
        Ok(SymbolAnswer::Ambiguous(places)) => return lookup_refusal(verb, symbol, Ok(Lookup::Ambiguous(places))),
        Ok(SymbolAnswer::NotFound { message }) => {
            (Outcome::Refused, Some(RefusalKind::SymbolNotFound), message)
        }
        Ok(SymbolAnswer::Stale { hash }) => (
            Outcome::Stale, None,
            format!("Code Chi Ting's index is behind the file that holds {symbol}: the file on disk has hash {hash}."),
        ),
        Err(error) => {
            let reason = format!("Code Chi Ting could not resolve {symbol}: {error}.");
            match error {
                TingError::OutsideRepo { .. } => (Outcome::Refused, Some(RefusalKind::OutsideRepo), reason),
                _ => (Outcome::Unavailable, None, reason),
            }
        }
    };
    let mut answer = file_answer(verb, outcome, vec![], Some(reason));
    answer.kind = kind;
    Err(Box::new(answer))
}
