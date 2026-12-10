/// The tokens of a text of `chars` characters: characters / 4, rounded half up, as graft counts them.
pub fn tokens_of(chars: u64) -> u64 {
    chars / 4 + u64::from(chars % 4 >= 2)
}
