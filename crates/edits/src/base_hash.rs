use serde::{Deserialize, Serialize};

/// The `base_hash` a write is given: the hash the caller last saw, or `absent` when the file must not exist yet.
/// It travels as one plain string; a hash is opaque lowercase hex here and is not validated (computing it is the
/// files crate's job).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum BaseHash {
    Hash(String),
    Absent,
}

impl From<String> for BaseHash {
    fn from(text: String) -> Self {
        if text == "absent" {
            BaseHash::Absent
        } else {
            BaseHash::Hash(text)
        }
    }
}

impl From<BaseHash> for String {
    fn from(base_hash: BaseHash) -> Self {
        match base_hash {
            BaseHash::Hash(hash) => hash,
            BaseHash::Absent => "absent".to_string(),
        }
    }
}
