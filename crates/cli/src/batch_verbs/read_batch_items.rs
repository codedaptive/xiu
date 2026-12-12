use super::{batch_item_from_json, BatchItemRequest};
use crate::args::{UsageError, VerbCall};
use serde_json::Value;

/// The `batch` call's items read into requests, in the caller's order, reading nothing in the repository and asking
/// Ting nothing. Usage errors: `items` that is not an array, and an item that cannot be read, named `item <n>: `
/// (0-based). An `edit` item reads; `check_item_paths` answers it once every item's paths have passed.
pub fn read_batch_items(call: &VerbCall) -> Result<Vec<BatchItemRequest>, UsageError> {
    let Some(items) = call.args.get("items").and_then(Value::as_array) else {
        return Err(UsageError { message: "`items` must be an array of items".to_string() });
    };
    let usage = |index: usize, problem: String| UsageError { message: format!("item {index}: {problem}") };
    items
        .iter()
        .enumerate()
        .map(|(index, item)| batch_item_from_json(item, call.dry_run).map_err(|problem| usage(index, problem)))
        .collect()
}
