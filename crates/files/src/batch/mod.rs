//! Batches: several file changes made whole or not at all, recovery after a kill, and undo of a finished batch.

mod apply_batch;
mod apply_item;
mod batch_item;
mod batch_outcome;
mod done_record;
mod pending_records;
mod plan_batch;
mod plan_recovery;
mod plan_undo;
mod prepare_batch;
mod recover;
mod recover_record;
mod recovered;
mod recovery_action;
mod stop_after;
mod sweep_temps;
mod undo_batch;
mod write_record;
#[cfg(test)]
mod apply_batch_tests;
#[cfg(test)]
mod apply_item_tests;
#[cfg(test)]
mod done_record_tests;
#[cfg(test)]
mod pending_records_tests;
#[cfg(test)]
mod plan_batch_tests;
#[cfg(test)]
mod plan_recovery_tests;
#[cfg(test)]
mod plan_undo_tests;
#[cfg(test)]
mod prepare_batch_tests;
#[cfg(test)]
mod recover_record_tests;
#[cfg(test)]
mod recover_tests;
#[cfg(test)]
mod recovered_tests;
#[cfg(test)]
mod recovery_action_tests;
#[cfg(test)]
mod stop_after_tests;
#[cfg(test)]
mod sweep_temps_tests;
#[cfg(test)]
mod undo_batch_tests;
#[cfg(test)]
mod write_record_tests;

pub use apply_batch::apply_batch;
pub use batch_item::BatchItem;
pub use batch_outcome::BatchOutcome;
pub use plan_batch::plan_batch;
pub use plan_recovery::plan_recovery;
pub use plan_undo::plan_undo;
pub use recover::recover;
pub use recovered::Recovered;
pub use recovery_action::RecoveryAction;
pub use undo_batch::undo_batch;
pub(crate) use apply_item::apply_item;
pub(crate) use done_record::done_record;
pub(crate) use pending_records::pending_records;
pub(crate) use prepare_batch::prepare_batch;
pub(crate) use recover_record::recover_record;
pub(crate) use stop_after::stop_after;
pub(crate) use sweep_temps::sweep_temps;
pub(crate) use write_record::write_record;
