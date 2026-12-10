use super::Verb;
use ting::Part;

impl Verb {
    /// The part of Code Chi Ting the command needs, as the "Needs Ting" column of `docs/spec/SPEC-xiu-surface.md`
    /// gives it; `None` for a command that runs without Ting. `batch` is `None` here: only its `edit` items need Ting.
    pub fn ting_part(self) -> Option<Part> {
        match self {
            Verb::Edit => Some(Part::A),
            Verb::Rename | Verb::Delete => Some(Part::B),
            Verb::Move | Verb::Inline => Some(Part::C),
            Verb::EditFile | Verb::Write | Verb::Batch | Verb::Undo | Verb::Stats => None,
        }
    }
}
