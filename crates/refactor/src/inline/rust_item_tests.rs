// codechi:test zut
use super::rust_item::rust_item;

#[test]
fn rust_item_rows() {
    for (words, expected) in [
        (vec!["extern", "crate", "serde", "as", "s", ";"], vec!["s"]),
        (vec!["extern", "crate", "serde", ";"], vec!["serde"]),
        (vec!["extern", "crate", "serde", "as", "_", ";"], vec![]),
        (vec!["extern", "\"", "{", "}"], vec![]),
    ] {
        let tokens: Vec<_> = words.iter().map(|&word| (word, 0)).collect();
        let mut explicit = vec![false; tokens.len()];
        for i in 0..tokens.len() {
            rust_item(&tokens, &mut explicit, i);
        }
        let names: Vec<_> = words.iter().zip(explicit).filter_map(|(&word, mark)| mark.then_some(word)).collect();
        assert_eq!(names, expected, "{words:?}");
    }
}
