use super::body_error::BodyError;
use super::empty::EMPTY;
use super::inline_language::InlineLanguage;
use super::unreadable::UNREADABLE;

pub(super) fn c3_statement(tokens: &[(usize, &str)], language: InlineLanguage) -> Result<bool, BodyError> {
    if tokens.contains(&(0, "@")) {
        return Err(BodyError::Decorated);
    }
    let unreadable = || BodyError::Unreadable(UNREADABLE.into());
    let [prefix @ .., (1, "}")] = tokens else {
        return Err(unreadable());
    };
    let open = prefix.iter().rposition(|token| *token == (0, "{")).ok_or_else(unreadable)?;
    let first = prefix.get(open + 1).ok_or_else(|| BodyError::Unreadable(EMPTY.into()))?;
    let implicit_return = language == InlineLanguage::Swift && has_result(&prefix[..open]);
    Ok(first.1 != "return" && !implicit_return)
}

fn has_result(header: &[(usize, &str)]) -> bool {
    header
        .windows(2)
        .position(|pair| pair == [(0, "-"), (0, ">")])
        .is_some_and(|arrow| !matches!(header[arrow + 2..], [(_, "Void")] | [(_, "("), (_, ")")]))
}
