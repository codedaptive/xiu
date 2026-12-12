use super::call_text::CallText;
use super::language::Language;
use super::CallPlace;

pub(super) fn read_call(
    content: &[u8],
    call: CallPlace,
    name: &str,
    language: Language,
) -> Result<CallText, String> {
    let _ = (content, call, name, language);
    todo!()
}
