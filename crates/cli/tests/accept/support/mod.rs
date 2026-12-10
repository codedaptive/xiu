//! Shared support for the acceptance items: scratch repositories, running ccxiu, reading its JSON answer,
//! SHA-256, the report line and folder snapshots.

mod binary;
mod call;
mod ccxiu;
mod diff;
mod item;
mod json;
mod json_parser;
mod parse;
mod run;
mod scratch;
mod sha256;
mod snapshot;

pub use call::Call;
pub use ccxiu::ccxiu;
pub use diff::diff;
pub use item::Item;
pub use json::Json;
pub use parse::parse;
pub use run::Run;
pub use scratch::Scratch;
pub use sha256::sha256_hex;
pub use snapshot::snapshot;
