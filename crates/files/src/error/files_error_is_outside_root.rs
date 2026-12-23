use super::{FilesError, RefusedWhy};

impl FilesError {
    pub fn is_outside_root(&self) -> bool {
        matches!(self, Self::Refused { why: RefusedWhy::OutsideRoot, .. })
    }
}
