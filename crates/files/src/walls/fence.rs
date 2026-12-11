//! Fence: the bounds a batch's writes are held to, carried down the batch chain.

#[derive(Clone, Copy, Debug)]
pub(crate) struct Fence<'a> {
    /// The CODETEAM_ZONE_WALLS value from the caller; `None` holds the batch to the root only.
    pub(crate) walls: Option<&'a str>,
}
