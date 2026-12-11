//! The zone walls: whether every path a caller is about to write lies inside the CODETEAM_ZONE_WALLS folders.

mod check_walls;
#[cfg(test)]
mod check_walls_tests;

pub use check_walls::check_walls;
