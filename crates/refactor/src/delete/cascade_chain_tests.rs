// codechi:test zit
use std::collections::HashMap;

use crate::delete::cascade_chain::cascade_chain;
use crate::delete::{ReachAnswers, Reachability};

/// B3 answers keyed by the length of the set asked about; a length with no entry answers nothing.
struct Rounds(HashMap<usize, Vec<&'static str>>);

impl ReachAnswers for Rounds {
    fn orphaned_by(&self, set: &[String]) -> Vec<String> {
        self.0.get(&set.len()).map(|ids| ids.iter().map(|id| id.to_string()).collect()).unwrap_or_default()
    }

    fn reachable(&self, _id: &str) -> Reachability {
        Reachability::default()
    }
}

#[test]
fn cascade_chain_rows() {
    // (row, B3 answer by set length, expected chain)
    type Row = (&'static str, Vec<(usize, Vec<&'static str>)>, Vec<&'static str>);
    let rows: Vec<Row> = vec![
        ("root alone", vec![], vec!["src/a.rs::root"]),
        (
            "three-symbol chain over successive rounds",
            vec![(1, vec!["src/a.rs::b"]), (2, vec!["src/a.rs::c"])],
            vec!["src/a.rs::root", "src/a.rs::b", "src/a.rs::c"],
        ),
        (
            "one round returning two ids, in answer order",
            vec![(1, vec!["src/a.rs::z", "src/a.rs::m"])],
            vec!["src/a.rs::root", "src/a.rs::z", "src/a.rs::m"],
        ),
        (
            "answer repeating ids already in the set ends the loop",
            vec![(1, vec!["src/a.rs::b"]), (2, vec!["src/a.rs::b", "src/a.rs::root"])],
            vec!["src/a.rs::root", "src/a.rs::b"],
        ),
        (
            "an id repeated within one answer is listed once",
            vec![(1, vec!["src/a.rs::b", "src/a.rs::b"])],
            vec!["src/a.rs::root", "src/a.rs::b"],
        ),
    ];
    for (row, rounds, expected) in rows {
        let answers = Rounds(rounds.into_iter().collect());
        assert_eq!(cascade_chain("src/a.rs::root", &answers), expected, "row: {row}");
    }
}
