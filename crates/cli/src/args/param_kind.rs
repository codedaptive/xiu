/// The kind of value a command's argument takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamKind {
    /// A string.
    Text,
    /// true or false.
    Flag,
    /// One of the listed strings.
    Choice(&'static [&'static str]),
    /// A JSON array of batch items.
    Items,
}
