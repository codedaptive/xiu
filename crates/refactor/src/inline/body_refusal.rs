use super::body_error::BodyError;
use super::decorated::DECORATED;

pub(super) fn body_refusal(name: &str, error: BodyError) -> String {
    match error {
        BodyError::Decorated => DECORATED.into(),
        BodyError::Unreadable(f) => format!("the body of `{name}` is not one expression: {f}"),
    }
}
