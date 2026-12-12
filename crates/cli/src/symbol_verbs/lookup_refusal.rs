use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use ting::{Lookup, TingError};

pub fn lookup_refusal<T>(verb: Verb, asked: &str, lookup: Result<Lookup<T>, TingError>) -> Result<T, Box<Answer>> {
    let (outcome, reason, places) = match lookup {
        Ok(Lookup::Answered(answer)) => return Ok(answer),
        Ok(Lookup::NotFound { message }) => (Outcome::Refused, message, vec![]),
        Ok(Lookup::NotCaughtUp { message, .. }) => (Outcome::Unavailable, message, vec![]),
        Ok(Lookup::Ambiguous(places)) => (
            Outcome::Refused,
            format!("{asked} names {} symbols, so nothing was changed.", places.len()),
            places,
        ),
        Err(error @ TingError::OutsideRepo { .. }) => (Outcome::Refused, error.to_string(), vec![]),
        Err(error) => (Outcome::Unavailable, error.to_string(), vec![]),
    };
    let mut answer = file_answer(verb, outcome, vec![], Some(reason));
    answer.candidates = places.into_iter().map(|p| edits::Candidate {
        id: p.id, file: p.file, start_line: p.start_line,
    }).collect();
    Err(Box::new(answer))
}
