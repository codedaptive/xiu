use crate::client::Part;

impl Part {
    pub fn commands(self) -> &'static [&'static str] {
        match self {
            Part::A => &["symbol", "symbols-in", "parse-check", "changed"],
            Part::B => &["references", "reachable", "orphaned-by"],
            Part::C => &["module-path", "imports", "inline-check"],
        }
    }
}
