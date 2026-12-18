// codechi:test zut
use crate::client::Part;

#[test]
fn commands() {
    let rows: [(Part, &[&str]); 3] = [
        (Part::A, &["symbol", "symbols-in", "parse-check", "changed"]),
        (Part::B, &["references", "reachable", "orphaned-by"]),
        (Part::C, &["module-path", "imports", "inline-check"]),
    ];
    for (part, expected) in rows {
        assert_eq!(part.commands(), expected, "part {part:?}");
    }
}
