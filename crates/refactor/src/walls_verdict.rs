//! The outcome of the zone-walls check.

/// Whether every path a command would write lies inside the zone walls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WallsVerdict {
    /// Every path is inside the walls, or no walls are set.
    Allowed,
    /// A path lies outside the walls; the caller refuses the command with exit 1.
    Refused {
        /// The first path outside the walls, exactly as the caller passed it.
        path: String,
        /// The refusal text the caller prints.
        reason: String,
    },
}
