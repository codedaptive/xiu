mod check_walls;
mod fence;
mod is_absolute;
#[cfg(test)]
mod check_walls_tests;
#[cfg(test)]
mod is_absolute_tests;

pub use check_walls::check_walls;
pub(crate) use fence::Fence;
pub(crate) use is_absolute::is_absolute;
