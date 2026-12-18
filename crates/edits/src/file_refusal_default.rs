use crate::{FileRefusal, Outcome};

impl Default for FileRefusal {
    fn default() -> Self {
        Self::new(Outcome::Refused, String::new())
    }
}
