use crate::completeness::Completeness;
use crate::lookup::Lookup;
use crate::not_found_or_candidates::not_found_or_candidates;
use crate::parse_answer::parse_answer;
use crate::ting_error::TingError;
use serde::de::{DeserializeOwned, IgnoredAny};

#[derive(serde::Deserialize)]
struct Shape {
    message: Option<IgnoredAny>,
}

#[derive(serde::Deserialize)]
struct Guidance {
    message: String,
    completeness: Completeness,
}

pub(crate) fn parse_lookup<T: DeserializeOwned>(text: &str) -> Result<Lookup<T>, TingError> {
    if let Some(answer) = not_found_or_candidates(text, |message| Lookup::NotFound { message }, Lookup::Ambiguous)? {
        return Ok(answer);
    }
    if parse_answer::<Shape>(text)?.message.is_some() {
        let Guidance { message, completeness } = parse_answer(text)?;
        return Ok(Lookup::NotCaughtUp { message, completeness });
    }
    Ok(Lookup::Answered(parse_answer(text)?))
}
