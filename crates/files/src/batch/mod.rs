//! Batches: several file changes made whole or not at all, recovery after a kill, and undo of a finished batch.

mod apply_batch;
mod apply_batch_within;
mod apply_fenced;
mod apply_item;
mod batch_item;
mod batch_outcome;
mod batches_folder;
mod done_changes;
mod done_record;
mod finished_record;
mod kept;
mod kept_new;
mod kept_op;
mod kept_side;
mod kept_sides;
mod kept_with_sides;
mod outside_walls;
mod pending_records;
mod plan_batch;
mod plan_batch_within;
mod plan_recovery;
mod plan_recovery_report;
mod plan_recovery_within;
mod plan_undo;
mod plan_undo_within;
mod prepare_batch;
mod read_held_record;
mod recover;
mod recover_record;
mod recover_report;
mod recover_within;
mod recovered;
mod recovery_action;
mod recovery_report;
mod recovery_report_new;
mod relative_error;
mod remove_made_folders;
mod restore_done;
mod stop_after;
mod sweep_temps;
mod undo_batch;
mod undo_batch_within;
mod undo_pending;
mod write_record;
#[cfg(test)]
mod kept_new_tests;
#[cfg(test)]
mod kept_op_tests;
#[cfg(test)]
mod kept_sides_tests;
#[cfg(test)]
mod kept_with_sides_tests;
#[cfg(test)]
mod outside_walls_tests;
#[cfg(test)]
mod recovered_tests;
#[cfg(test)]
mod recovery_action_tests;
#[cfg(test)]
mod recovery_report_new_tests;
#[cfg(test)]
mod relative_error_tests;
#[cfg(test)]
mod stop_after_tests;

pub use apply_batch::apply_batch;
pub use apply_batch_within::apply_batch_within;
pub use batch_item::BatchItem;
pub use batch_outcome::BatchOutcome;
pub use done_changes::done_changes;
pub use kept::Kept;
pub use kept_op::KeptOp;
pub use kept_side::KeptSide;
pub use plan_batch::plan_batch;
pub use plan_batch_within::plan_batch_within;
pub use plan_recovery::plan_recovery;
pub use plan_recovery_report::plan_recovery_report;
pub use plan_recovery_within::plan_recovery_within;
pub use plan_undo::plan_undo;
pub use plan_undo_within::plan_undo_within;
pub use recover::recover;
pub use recover_report::recover_report;
pub use recover_within::recover_within;
pub use recovered::Recovered;
pub use recovery_action::RecoveryAction;
pub use recovery_report::RecoveryReport;
pub use undo_batch::undo_batch;
pub use undo_batch_within::undo_batch_within;
pub(crate) use apply_fenced::apply_fenced;
pub(crate) use apply_item::apply_item;
pub(crate) use batches_folder::batches_folder;
pub(crate) use done_record::done_record;
pub(crate) use finished_record::finished_record;
pub(crate) use kept_sides::kept_sides;
pub(crate) use outside_walls::outside_walls;
pub(crate) use pending_records::pending_records;
pub(crate) use prepare_batch::prepare_batch;
pub(crate) use read_held_record::read_held_record;
pub(crate) use recover_record::recover_record;
pub(crate) use relative_error::relative_error;
pub(crate) use remove_made_folders::remove_made_folders;
pub(crate) use restore_done::restore_done;
pub(crate) use stop_after::stop_after;
pub(crate) use sweep_temps::sweep_temps;
pub(crate) use undo_pending::undo_pending;
pub(crate) use write_record::write_record;
