// What one delete call with a cascade mode did, as `delete_cascade` reports it.

/// The outcome of `delete_cascade`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CascadeOutcome {
    /// The root failed the refusal decision; nothing was removed.
    Refused {
        /// The decision's sentence naming the cause.
        reason: String,
    },
    /// Preview: nothing was removed. The chain is B3's fixpoint from the root, root first, and may include a member
    /// that apply would stop at because Ting still reports it reached.
    Previewed {
        /// The chain in discovery order, root first.
        chain: Vec<String>,
    },
    /// Off, or an apply that removed the whole chain.
    Removed {
        /// The ids removed, in the order they were removed.
        removed: Vec<String>,
    },
    /// Apply stopped at a member Ting still reports reached. Members already removed stay removed: each cascade step
    /// is whole, the cascade as a whole is not (CHARTER "what it does" 6, "step by step"; ACCEPT A18). This is a
    /// reported outcome, not a refusal of the call; the exit code is the cli's to map.
    Stopped {
        /// The ids removed before the stop, in order.
        removed: Vec<String>,
        /// The member apply stopped at; it was not removed.
        at: String,
        /// The decision's sentence naming why `at` is still reached.
        reason: String,
    },
}
