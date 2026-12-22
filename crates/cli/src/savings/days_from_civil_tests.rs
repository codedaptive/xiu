// codechi:test zut
use super::days_from_civil;

#[test]
fn days_from_civil_counts_days_since_1970() {
    let rows = [
        ((1970, 1, 1), 0),
        ((1970, 3, 1), 59),
        ((1972, 3, 1), 790),
        ((2000, 2, 29), 11_016),
        ((2000, 3, 1), 11_017),
        ((2025, 12, 10), 20_432),
        ((2026, 1, 1), 20_454),
        ((2100, 3, 1), 47_541),
    ];
    for ((year, month, day), want) in rows {
        assert_eq!(days_from_civil(year, month, day), want, "{year}-{month}-{day}");
    }
}
