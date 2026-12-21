use crate::ting_error::TingError;
use serde::de::DeserializeOwned;

pub(crate) fn parse_answer<T: DeserializeOwned>(text: &str) -> Result<T, TingError> {
    serde_json::from_str(text).map_err(|error| TingError::Unreadable { detail: error.to_string() })
}
