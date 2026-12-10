//! The batch verbs, `batch` and `undo`, and the recovery every call runs first, on the files crate's batch writer.

mod batch_item_from_json;
#[cfg(test)]
mod batch_item_from_json_tests;
mod batch_item_request;
mod file_change_from_record;
#[cfg(test)]
mod file_change_from_record_tests;
mod files_error_answer;
#[cfg(test)]
mod files_error_answer_tests;
mod notify_changed;
#[cfg(test)]
mod notify_changed_tests;
mod plan_batch_items;
mod plan_stop;
mod planned_batch;
mod resolve_destination;
mod run_batch;
mod run_recovery;
mod run_undo;

pub use batch_item_from_json::batch_item_from_json;
pub use batch_item_request::BatchItemRequest;
pub use file_change_from_record::file_change_from_record;
pub use files_error_answer::files_error_answer;
pub use notify_changed::notify_changed;
pub use plan_batch_items::plan_batch_items;
pub use plan_stop::PlanStop;
pub use planned_batch::PlannedBatch;
pub use resolve_destination::resolve_destination;
pub use run_batch::run_batch;
pub use run_recovery::run_recovery;
pub use run_undo::run_undo;
