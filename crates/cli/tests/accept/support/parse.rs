//! Reads one `--json` answer; the reader itself is in json_parser.rs.

use super::json::Json;
use super::json_parser::Parser;

/// Parses `text` as exactly one JSON value, with whitespace allowed around it.
pub fn parse(text: &str) -> Result<Json, String> {
    Parser::new(text).document()
}
