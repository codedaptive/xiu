pub(super) fn ends_in_closed_range(tokens: &[(&str, u32)]) -> bool {
    matches!(tokens, [.., (".", _), (".", _), (".", _)])
        && tokens[tokens.len() - 3..]
            .windows(2)
            .all(|pair| pair[0].0.as_bytes().as_ptr_range().end == pair[1].0.as_ptr())
}
