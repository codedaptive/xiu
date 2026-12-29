#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Extension {
    Emitted,
    Source,
    Omitted,
}
