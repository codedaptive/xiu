use super::ts_extension::Extension;
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Style {
    pub(super) folder: bool,
    pub(super) extensions: BTreeSet<Extension>,
}
