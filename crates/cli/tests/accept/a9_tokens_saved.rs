//! Acceptance item A9: the tokens-saved line (docs/spec/ACCEPT-xiu.md, Step 1; MISSION-xiu.md "Tokens saved").

use crate::support::{ccxiu, parse, Item, Json, Run, Scratch};

/// Every file has this content and a six-character name. The per-file baseline (the read the agent did not make)
/// is the binary's pick; equal files earn equal credit, so the counts compare without knowing that baseline.
const TEXT: &str = "token text\n";

#[test]
#[ignore]
fn a9_tokens_saved() {
    let _item = Item::new("A9", "tokens-saved line counts once per file per session, at most 8 files");
    let s = Scratch::new("a9-tokens");
    for path in ["n0.txt", "s0.txt", "o0.txt"].into_iter().chain(names('g', 8).iter().map(String::as_str)) {
        s.write(path, TEXT.as_bytes());
    }
    for path in names('h', 10) {
        s.write(&path, TEXT.as_bytes());
    }
    let mut wrong = Vec::new();
    // Each row must be a written edit first: a refused one counts nothing, so a 0 row would pass on it.
    let mut want = |label: &str, run: &Run, ok: &dyn Fn(i64) -> bool| -> Option<i64> {
        let answer = parse(run.stdout.trim()).ok();
        let outcome = answer.as_ref().and_then(|a| a.get("outcome")).and_then(Json::as_str);
        let got = answer.as_ref().and_then(|a| a.get("tokens_saved")).and_then(Json::as_i64);
        if run.code != 0 || outcome != Some("written") || !got.is_some_and(ok) {
            let seen = format!("exit {}, outcome {outcome:?}, tokens_saved {got:?}", run.code);
            wrong.push(format!("{label}: {seen}\n{}", run.describe()));
        }
        got
    };

    // Equal files with equal-length names earn the same credit without and with a session.
    let run = edit(&s, None, "n0.txt", "token", "TOKEN");
    let no_session = want("no session still records", &run, &|t| t > 0);

    let run = edit(&s, Some("accept-a9-once"), "s0.txt", "token", "TOKEN");
    want("first edit of s0.txt", &run, &|t| Some(t) == no_session && t > 0);
    let run = edit(&s, Some("accept-a9-once"), "s0.txt", "text", "TEXT");
    want("second edit of s0.txt, same session", &run, &|t| t == 0);
    let run = edit(&s, Some("accept-a9-other"), "s0.txt", "TEXT", "text");
    want("edit of s0.txt in a new session", &run, &|t| t > 0);

    // Credit is per file, not per call: one file earns t1, eight files 8 * t1, and ten files are capped at 8.
    let run = batch(&s, "accept-a9-one", &names('o', 1));
    let t1 = want("batch of 1 file", &run, &|t| t > 0);
    let run = batch(&s, "accept-a9-eight", &names('g', 8));
    let t8 = match t1 {
        Some(t1) => want("batch of 8 files counts 8 times 1", &run, &|t| t == 8 * t1),
        None => None,
    };
    let run = batch(&s, "accept-a9-ten", &names('h', 10));
    if let Some(t8) = t8 {
        want("batch of 10 files counts 8", &run, &|t| t == t8);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

fn names(prefix: char, count: usize) -> Vec<String> {
    (0..count).map(|i| format!("{prefix}{i}.txt")).collect()
}

fn edit(s: &Scratch, session: Option<&str>, path: &str, old: &str, new: &str) -> Run {
    let call = ccxiu(s, "edit-file").positional(path).arg("old_string", old).arg("new_string", new);
    match session {
        Some(id) => call.env("CODETEAM_SESSION", id).run(),
        None => call.run(),
    }
}

fn batch(s: &Scratch, session: &str, paths: &[String]) -> Run {
    let items: Vec<String> = paths
        .iter()
        .map(|path| format!(r#"{{"op":"edit_file","path":"{path}","old_string":"token","new_string":"TOKEN"}}"#))
        .collect();
    ccxiu(s, "batch").arg("items", &format!("[{}]", items.join(","))).env("CODETEAM_SESSION", session).run()
}
