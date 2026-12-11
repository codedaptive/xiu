//! Fence: the bounds a batch's writes are held to, carried down the batch chain.

/// Present, every path the batch writes, deletes or restores is resolved through its symlinks and held to the
/// canonical root and, when `walls` are set, to the zone walls. Absent (`None` where a reader takes an
/// `Option<Fence>`, as done_changes passes), paths are joined to the root and read as given.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fence<'a> {
    /// The CODETEAM_ZONE_WALLS value from the caller; `None` holds the batch to the root only.
    pub(crate) walls: Option<&'a str>,
}
