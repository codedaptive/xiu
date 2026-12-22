// codechi:test zut
use super::tokens_of;

#[test]
fn tokens_of_divides_by_four_rounding_half_up() {
    let rows = [(0, 0), (1, 0), (2, 1), (3, 1), (4, 1), (6, 2), (2_161_007, 540_252)];
    for (chars, tokens) in rows {
        assert_eq!(tokens_of(chars), tokens, "{chars} chars");
    }
}
