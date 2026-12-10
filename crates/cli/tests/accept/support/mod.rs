//! Shared support for the acceptance items: scratch repositories, running ccxiu, reading its JSON answer,
//! SHA-256, the report line and folder snapshots.

// Each item uses only some of these helpers; the rest would warn as unused in that item's view.
#![allow(dead_code)]

pub mod ccxiu;
pub mod json;
mod json_parser;
pub mod report;
pub mod scratch;
pub mod sha256;
pub mod tree;

pub use ccxiu::{ccxiu, Call, Run};
pub use json::{parse, Json};
pub use report::item;
pub use scratch::Scratch;
pub use sha256::sha256_hex;
pub use tree::{diff, snapshot};
