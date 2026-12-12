use crate::args::Verb;
use serde_json::{json, Map, Value};

pub fn symbol_canonical(verb: Verb, symbol: &str, args: &Map<String, Value>) -> Vec<u8> {
    json!({"verb":verb.cli_name(), "symbol":symbol, "args":args}).to_string().into_bytes()
}
