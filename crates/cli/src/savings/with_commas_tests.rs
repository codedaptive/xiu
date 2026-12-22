// codechi:test zut
use super::with_commas::with_commas;

#[test]
fn with_commas_groups_digits_in_threes() {
    let rows = [(0, "0"), (999, "999"), (1000, "1,000"), (526_660, "526,660"), (1_234_567, "1,234,567")];
    for (n, want) in rows {
        assert_eq!(with_commas(n), want, "{n}");
    }
}
