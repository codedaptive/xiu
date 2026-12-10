use serde::ser::{Serialize, SerializeSeq, Serializer};

/// The changed lines of the new file, 1-based and inclusive: `[first, last]` in the answer, `[]` when there are
/// none (an empty file).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LinesChanged(pub Option<(usize, usize)>);

impl Serialize for LinesChanged {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let Some((first, last)) = self.0 else {
            return serializer.serialize_seq(Some(0))?.end();
        };
        let mut seq = serializer.serialize_seq(Some(2))?;
        seq.serialize_element(&first)?;
        seq.serialize_element(&last)?;
        seq.end()
    }
}
