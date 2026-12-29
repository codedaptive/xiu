use crate::inline_param::InlineParam;
use crate::refusal_reason::RefusalReason;
use serde::de::Error;
use serde::{Deserialize, Deserializer};

#[derive(serde::Deserialize)]
pub(crate) struct RawVerdict {
    pub(crate) inlinable: bool,
    pub(crate) body: Option<String>,
    #[serde(default, deserialize_with = "params")]
    pub(crate) params: Option<Vec<InlineParam>>,
    pub(crate) reason: Option<RefusalReason>,
}

#[derive(Deserialize)]
struct RawParam {
    name: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    text: Option<String>,
}

fn params<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Vec<InlineParam>>, D::Error> {
    Option::<Vec<RawParam>>::deserialize(deserializer)?
        .map(|params| {
            params
                .into_iter()
                .enumerate()
                .map(|(index, RawParam { name, text })| {
                    let receiver = index == 0 && name.as_deref().is_some_and(|name| !name.is_empty());
                    let text = text
                        .or_else(|| receiver.then(String::new))
                        .ok_or_else(|| D::Error::custom("parameter text is null but it is not a named leading receiver"))?;
                    Ok(InlineParam { name, text })
                })
                .collect()
        })
        .transpose()
}
