use super::settle_savings;
use crate::answer::{Answer, FileChange, Outcome};
use crate::args::Verb;
use edits::LinesChanged;
use std::path::Path;

/// A case: its name, the outcome, whether JSON, the env's variables, the tokens_saved set and the line given.
type Row<'a> = (&'a str, Outcome, bool, &'a [(&'a str, &'a str)], u64, Option<&'a str>);

fn answer(outcome: Outcome) -> Answer {
    Answer {
        verb: Verb::Rename,
        outcome,
        files: vec![FileChange {
            path: "lib.rs".to_string(),
            old_hash: Some("h0".to_string()),
            old_chars: 4000,
            new_hash: Some("h1".to_string()),
            lines_changed: LinesChanged(Some((1, 1))),
            eol: None,
        }],
        batch_id: None,
        reason: None,
        candidates: Vec::new(),
        recovered: Vec::new(),
        kept: Vec::new(),
        next: "n".to_string(),
        tokens_saved: 7,
        repeated: false,
    }
}

/// The env has only what a row sets: no HOME, so no config is read and no log is written.
#[test]
fn settle_savings_sets_tokens_saved_and_gives_the_line() {
    // Baseline: 4000 characters are 1000 tokens. Text without the line, "rename: written\nfile lib.rs h1\nnext: n\n",
    // is 39 characters, 10 tokens. The JSON without tokens_saved,
    // {"files":[{"lines_changed":[1,1],"new_hash":"h1","old_hash":"h0","path":"lib.rs"}],"next":"n","ok":true,"outcome":"written","verb":"rename"},
    // is 140 characters, 35 tokens.
    let on: &[(&str, &str)] = &[("CCXIU_TOKENS_SAVED", "1")];
    let rows: [Row; 6] = [
        ("text, line off by default", Outcome::Written, false, &[], 990, None),
        ("text, line on", Outcome::Written, false, on, 990, Some("[ccxiu] saved ≈ 990 tokens (estimate)")),
        ("json, line on", Outcome::Written, true, on, 965, None),
        ("planned text", Outcome::Planned, false, on, 0, Some("[ccxiu] saved ≈ 0 tokens (estimate)")),
        ("planned json", Outcome::Planned, true, on, 0, None),
        ("refused text", Outcome::Refused, false, on, 0, Some("[ccxiu] saved ≈ 0 tokens (estimate)")),
    ];
    for (case, outcome, json, vars, tokens_saved, line) in rows {
        let mut answer = answer(outcome);
        let mut warnings = Vec::new();
        let env = |key: &str| vars.iter().find(|(k, _)| *k == key).map(|(_, v)| v.to_string());
        let got = settle_savings(&mut answer, json, Path::new("/no/such/repo"), &env, 0, &mut |w| warnings.push(w));
        assert_eq!(got.as_deref(), line, "{case}");
        assert_eq!(answer.tokens_saved, tokens_saved, "{case}");
        assert!(warnings.is_empty(), "{case}: {warnings:?}");
    }
}
