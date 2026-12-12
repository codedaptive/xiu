//! Reading a file's current bytes.

mod classify;
mod read_current;
mod read_current_at;

pub(crate) use read_current::read_current;
pub use read_current_at::read_current_at;
pub(crate) use classify::classify;
