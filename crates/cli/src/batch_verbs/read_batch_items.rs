use super::{batch_item_from_json, BatchItemRequest};
use crate::args::{UsageError, VerbCall};
use edits::TingClient;
use serde_json::Value;
use ting::Part;

/// The `batch` call's items read into requests, in the caller's order, reading nothing in the repository. Usage
/// errors: `items` that is not an array; an item that cannot be read, named `item <n>: ` (0-based); and, once every
/// item reads, the first `edit` item while `ting` answers part A, since symbol edits in a batch are not in this
/// build yet. Ting is asked only when some item is an `edit`; while it does not answer, the batch answers
/// unavailable when it runs.
pub fn read_batch_items(call: &VerbCall, ting: &dyn TingClient) -> Result<Vec<BatchItemRequest>, UsageError> {
    let Some(items) = call.args.get("items").and_then(Value::as_array) else {
        return Err(UsageError { message: "`items` must be an array of items".to_string() });
    };
    let usage = |index: usize, problem: String| UsageError { message: format!("item {index}: {problem}") };
    let requests = items
        .iter()
        .enumerate()
        .map(|(index, item)| batch_item_from_json(item, call.dry_run).map_err(|problem| usage(index, problem)))
        .collect::<Result<Vec<_>, _>>()?;
    let first_edit = requests.iter().position(|request| matches!(request, BatchItemRequest::Edit));
    if let Some(index) = first_edit.filter(|_| ting.answers(Part::A)) {
        return Err(usage(index, "`edit` items in a batch are not in this build yet".to_string()));
    }
    Ok(requests)
}
