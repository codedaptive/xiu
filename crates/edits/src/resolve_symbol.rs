use crate::{Candidate, EditSymbolRefusal, Outcome, RefusalCause};
use std::path::Path;
use ting::{FoundSymbol, SymbolAnswer, TingError};

pub fn resolve_symbol(
    ting: &dyn ting::Ting,
    repo: &Path,
    symbol: &str,
) -> Result<FoundSymbol, EditSymbolRefusal> {
    let (cause, outcome, reason, candidates) = match ting.symbol(repo, symbol) {
        Ok(SymbolAnswer::Found(found)) => return Ok(found),
        Ok(SymbolAnswer::Ambiguous(places)) => {
            let candidates: Vec<Candidate> = places
                .into_iter()
                .map(|place| Candidate { id: place.id, file: place.file, start_line: place.start_line })
                .collect();
            let reason = format!("{symbol} names {} symbols, so nothing was changed.", candidates.len());
            (RefusalCause::SymbolAmbiguous, Outcome::Refused, reason, candidates)
        }
        Ok(SymbolAnswer::NotFound { message }) => {
            (RefusalCause::SymbolNotFound, Outcome::Refused, message, Vec::new())
        }
        Ok(SymbolAnswer::Stale { hash }) => (
            RefusalCause::IndexBehind,
            Outcome::Stale,
            format!("Code Chi Ting's index is behind the file that holds {symbol}: the file on disk has hash {hash}."),
            Vec::new(),
        ),
        Ok(SymbolAnswer::NotIndexed { file, .. }) => (
            RefusalCause::NotIndexed,
            Outcome::Unavailable,
            format!("{file} is not in Ting's index"),
            Vec::new(),
        ),
        Err(error) => {
            let (cause, outcome) = match error {
                TingError::OutsideRepo { .. } => (RefusalCause::OtherFolderIndex, Outcome::Refused),
                _ => (RefusalCause::TingUnavailable, Outcome::Unavailable),
            };
            (cause, outcome, format!("Code Chi Ting could not resolve {symbol}: {error}."), Vec::new())
        }
    };
    Err(EditSymbolRefusal::caused(cause, outcome, reason, candidates))
}
