use super::swift_tokens::swift_tokens;

pub fn has_swift_whole_name(text: &str, name: &str) -> bool {
    let tokens = swift_tokens(text);
    tokens.iter().enumerate().any(|(i, &(word, _))| {
        word == name && (i == 0 || tokens[i - 1].0 != "." || ends_in_closed_range(&tokens[..i]))
    })
}

fn ends_in_closed_range(tokens: &[(&str, u32)]) -> bool {
    matches!(tokens, [.., (".", _), (".", _), (".", _)])
        && tokens[tokens.len() - 3..]
            .windows(2)
            .all(|pair| pair[0].0.as_bytes().as_ptr_range().end == pair[1].0.as_ptr())
}
