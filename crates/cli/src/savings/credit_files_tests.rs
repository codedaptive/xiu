// codechi:test zut
use std::collections::BTreeSet;

use super::credit_files;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn credit_files_skips_seen_and_repeats_and_takes_eight() {
    let rows: [(&[&str], &[&str], &[&str]); 5] = [
        (&[], &[], &[]),
        (&["/r/b.rs", "/r/a.rs"], &[], &["/r/b.rs", "/r/a.rs"]),
        (&["/r/a.rs", "/r/b.rs", "/r/c.rs"], &["/r/b.rs"], &["/r/a.rs", "/r/c.rs"]),
        (&["/r/a.rs", "/r/a.rs", "/r/b.rs"], &[], &["/r/a.rs", "/r/b.rs"]),
        (
            &["/1", "/2", "/1", "/3", "/4", "/5", "/6", "/7", "/8", "/9", "/10"],
            &["/2"],
            &["/1", "/3", "/4", "/5", "/6", "/7", "/8", "/9"],
        ),
    ];
    for (candidates, seen, want) in rows {
        let seen: BTreeSet<String> = strings(seen).into_iter().collect();
        assert_eq!(credit_files(&strings(candidates), &seen), strings(want), "{candidates:?} seen {seen:?}");
    }
}
