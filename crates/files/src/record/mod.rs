//! The batch record: its JSON shape, where it lives, reading it, and putting back the files it changed.

mod batch_record;
mod batch_state;
mod check_batch_path;
mod current_hash;
mod file_change;
mod from_hex;
mod read_record;
mod record_file;
mod record_op;
mod record_path;
mod record_sides;
mod restore_record;
mod restore_side;
mod side;
mod side_hash;
mod to_hex;
mod undo_steps;
#[cfg(test)]
mod batch_record_tests;
#[cfg(test)]
mod batch_state_tests;
#[cfg(test)]
mod check_batch_path_tests;
#[cfg(test)]
mod file_change_tests;
#[cfg(test)]
mod from_hex_tests;
#[cfg(test)]
mod record_file_tests;
#[cfg(test)]
mod record_op_tests;
#[cfg(test)]
mod record_path_tests;
#[cfg(test)]
mod record_sides_tests;
#[cfg(test)]
mod to_hex_tests;
#[cfg(test)]
mod undo_steps_tests;

pub use batch_record::BatchRecord;
pub use batch_state::BatchState;
pub use file_change::FileChange;
pub use record_file::RecordFile;
pub use record_op::RecordOp;
pub(crate) use check_batch_path::check_batch_path;
pub(crate) use current_hash::current_hash;
pub(crate) use from_hex::from_hex;
pub(crate) use read_record::read_record;
pub(crate) use record_path::record_path;
pub(crate) use record_sides::record_sides;
pub(crate) use restore_record::restore_record;
pub(crate) use restore_side::restore_side;
pub(crate) use side::Side;
pub(crate) use side_hash::side_hash;
pub(crate) use to_hex::to_hex;
pub(crate) use undo_steps::undo_steps;
