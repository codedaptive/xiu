use super::TingReachAnswers;
use crate::answer::{file_answer, not_indexed_answer, Answer, Outcome};
use crate::args::Verb;
use crate::symbol_verbs::lookup_refusal;
use refactor::byte_column;
use std::collections::hash_map::Entry;
use ting::{Lookup, Orphan, SymbolAnswer};

pub(super) fn member_columns(
    answers: &TingReachAnswers<'_>, member: &Orphan,
) -> Result<(usize, usize), Box<Answer>> {
    let stale = || Box::new(file_answer(
        Verb::Delete, Outcome::Stale, vec![], Some(format!("{}: stale hash", member.file)),
    ));
    let mut places = answers.places.borrow_mut();
    let place = match places.entry(member.id.clone()) {
        Entry::Occupied(entry) => entry.into_mut(),
        Entry::Vacant(entry) => {
            let lookup = match answers.ting.symbol(answers.repo, &member.id) {
                Ok(SymbolAnswer::Found(found)) => Lookup::Answered(found.place),
                Ok(SymbolAnswer::Ambiguous(places)) => Lookup::Ambiguous(places),
                Ok(SymbolAnswer::NotFound { message }) => Lookup::NotFound { message },
                Ok(SymbolAnswer::NotIndexed { .. }) => {
                    return Err(Box::new(not_indexed_answer(Verb::Delete, &member.file)));
                }
                Ok(SymbolAnswer::Stale { .. }) => return Err(stale()),
                Err(error) => return lookup_refusal(Verb::Delete, &member.id, Err(error)),
            };
            entry.insert(lookup_refusal(Verb::Delete, &member.id, Ok(lookup)).map_err(|mut answer| {
                answer.reason = answer.reason.map(|reason| format!("{}: {reason}", member.file));
                answer
            })?)
        }
    };
    let seen = answers.seen.borrow();
    let content = seen.get(&place.hash).ok_or_else(stale)?;
    Ok((
        byte_column(content, usize::try_from(place.start_line).map_err(|_| stale())?, place.start_byte),
        byte_column(content, usize::try_from(place.end_line).map_err(|_| stale())?, place.end_byte),
    ))
}
