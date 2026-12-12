// The parts of docs/spec/SPEC-ting-xiu.md. Each Xiu command needs one of them answered by Ting.

/// A part of the Ting contract, built by Ting in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// Part A, one symbol: what `edit` needs.
    A,
    /// Part B, references and reachability: what `rename` and `delete` need.
    B,
    /// Part C, move and inline: what `move` and `inline` need.
    C,
}
