// The ccting commands each part of docs/spec/SPEC-ting-xiu.md names; a part is answered only when Ting answers all
// of them.
use crate::part::Part;

impl Part {
    /// The `ccting` commands of this part, in the spec's order.
    pub fn commands(self) -> &'static [&'static str] {
        match self {
            Part::A => &["symbol", "symbols-in", "parse-check", "changed"],
            Part::B => &["references", "reachable", "orphaned-by"],
            Part::C => &["module-path", "imports", "inline-check"],
        }
    }
}
