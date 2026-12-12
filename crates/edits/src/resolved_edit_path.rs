use crate::ResolvedEdit;

impl ResolvedEdit {
    pub fn path(&self) -> &str {
        &self.found.place.file
    }
}
