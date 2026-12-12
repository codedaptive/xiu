use super::Verb;
use ting::Part;

impl Verb {
    pub fn ting_parts(self) -> &'static [Part] {
        match self {
            Verb::Edit => &[Part::A],
            Verb::Rename | Verb::Delete => &[Part::B],
            Verb::Move => &[Part::B, Part::C],
            Verb::Inline => &[Part::C],
            Verb::EditFile | Verb::Write | Verb::Batch | Verb::Undo | Verb::Stats => &[],
        }
    }
}
