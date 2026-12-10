// Reads ccting's JSON answer text into the typed answer.
use crate::ting_error::TingError;
use serde::de::DeserializeOwned;

/// The answer `text` as `T`; text that is not that JSON is `Unreadable`, with serde_json's reason.
pub(crate) fn parse_answer<T: DeserializeOwned>(text: &str) -> Result<T, TingError> {
    serde_json::from_str(text).map_err(|error| TingError::Unreadable { detail: error.to_string() })
}
