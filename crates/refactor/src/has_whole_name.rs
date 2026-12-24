use crate::matches_whole_name::matches_whole_name;

pub(crate) fn has_whole_name(text: &[u8], name: &str, dollar: bool) -> bool {
    !name.is_empty() && (0..text.len()).any(|at| matches_whole_name(text, at, at + name.len(), name, dollar))
}
