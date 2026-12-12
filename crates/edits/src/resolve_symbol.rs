use crate::{Candidate, EditSymbolRefusal, Outcome, TingClient};
use std::path::Path;
use ting::{FoundSymbol, SymbolAnswer, TingError};

/// Asks Ting (A1) for the one symbol `symbol` names. Found: its place and source. Any other answer is the refusal
/// the answer carries: a name matching more than one symbol (duplicate ids included) is refused with the
/// candidates in Ting's order, never one picked; not found is refused with Ting's message; a stale index is stale;
/// an answer from another folder's index is refused; and any other Ting error is unavailable.
pub(crate) fn resolve_symbol(ting: &dyn TingClient, repo: &Path, symbol: &str) -> Result<FoundSymbol, EditSymbolRefusal> {
    let (outcome, reason, candidates) = match ting.symbol(repo, symbol) {
        Ok(SymbolAnswer::Found(found)) => return Ok(found),
        Ok(SymbolAnswer::Ambiguous(places)) => {
            let candidates: Vec<Candidate> = places
                .into_iter()
                .map(|place| Candidate { id: place.id, file: place.file, start_line: place.start_line })
                .collect();
            let reason = format!("{symbol} names {} symbols, so nothing was changed.", candidates.len());
            (Outcome::Refused, reason, candidates)
        }
        Ok(SymbolAnswer::NotFound { message }) => (Outcome::Refused, message, Vec::new()),
        Ok(SymbolAnswer::Stale { hash }) => (
            Outcome::Stale,
            format!("Code Chi Ting's index is behind the file that holds {symbol}: the file on disk has hash {hash}."),
            Vec::new(),
        ),
        Err(error) => {
            let outcome =
                if matches!(error, TingError::OutsideRepo { .. }) { Outcome::Refused } else { Outcome::Unavailable };
            (outcome, format!("Code Chi Ting could not resolve {symbol}: {error}."), Vec::new())
        }
    };
    Err(EditSymbolRefusal::Answer { outcome, reason, candidates })
}
