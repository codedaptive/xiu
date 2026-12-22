//! Acceptance item A9: tokens saved (docs/spec/ACCEPT-xiu.md A9; SPEC-xiu-surface.md "Tokens saved").

use crate::support::{ccxiu, parse, Item, Run, Scratch};
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Every file is 4000 ASCII characters. The baseline is a file's size before the write, characters / 4, so each
/// credited file is worth 1000 tokens: more than any answer here, the 10-file batch's included, so every credited
/// edit saves more than 0. "token" and "text" each appear once, so every old string is found exactly once.
fn fixture() -> String {
    format!("token text\n{}\n", "-".repeat(3988))
}

const LINE_START: &str = "[ccxiu] saved ≈ ";
const LINE_END: &str = " tokens (estimate)";

#[test]
#[ignore]
fn a9_tokens_saved() {
    let _item = Item::new("A9", "tokens saved: a record per call, once per file per session, at most 8, the line, stats");
    let mut wrong = Vec::new();
    credit_record_and_stats(&mut wrong);
    line_switch(&mut wrong);
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

fn credit_record_and_stats(wrong: &mut Vec<String>) {
    let s = Scratch::new("a9-tokens");
    for path in ["n0.txt".to_string(), "s0.txt".to_string()].into_iter().chain(names('h', 10)) {
        s.write(&path, fixture().as_bytes());
    }
    let log = s.home().join(".local/state/ccxiu/savings.jsonl");
    let mut calls = 0;
    let mut saved_sum = 0;
    let mut want = |label: &str, run: &Run, code: i32, outcome: &str, ok: &dyn Fn(i64) -> bool| {
        calls += 1;
        let answer = parse(run.stdout.trim()).ok();
        let got_outcome = answer.as_ref().and_then(|a| a.get("outcome")).and_then(Value::as_str);
        let got = answer.as_ref().and_then(|a| a.get("tokens_saved")).and_then(Value::as_i64);
        saved_sum += got.unwrap_or(0);
        if run.code != code || got_outcome != Some(outcome) || !got.is_some_and(ok) {
            let seen = format!("exit {}, outcome {got_outcome:?}, tokens_saved {got:?}", run.code);
            wrong.push(format!("{label}: {seen}\n{}", run.describe()));
        }
    };

    // Each credit row is a written edit first: a refused one saves 0, so a 0 row would pass on it.
    want("no session", &edit(&s, None, "n0.txt", "token", "TOKEN"), 0, "written", &|t| t > 0);
    want("first edit of s0.txt", &edit(&s, Some("accept-a9-once"), "s0.txt", "token", "TOKEN"), 0, "written", &|t| t > 0);
    let run = edit(&s, Some("accept-a9-once"), "s0.txt", "text", "TEXT");
    want("second edit of s0.txt, same session", &run, 0, "written", &|t| t == 0);
    let run = edit(&s, Some("accept-a9-other"), "s0.txt", "TEXT", "text");
    want("edit of s0.txt in a new session", &run, 0, "written", &|t| t > 0);
    want("batch of 10 files", &batch(&s, "accept-a9-ten", &names('h', 10)), 0, "written", &|t| t > 0);
    let before = log_lines(&log).len();
    let run = edit(&s, None, "n0.txt", "not in the file", "x");
    want("refusal", &run, 1, "refused", &|t| t == 0);

    let lines = log_lines(&log);
    if lines.len() != before + 1 {
        wrong.push(format!("refusal appends one record line: {before} lines before, {} after", lines.len()));
    }
    if lines.len() != calls {
        wrong.push(format!("one record line per call: {calls} calls, {} lines\n{}", lines.len(), lines.join("\n")));
    }
    // The batch is the fifth call and the refusal the sixth: the cap is read from the batch's record.
    record_is(wrong, "batch of 10 files", lines.get(4), 8, 8000);
    record_is(wrong, "refusal", lines.get(5), 0, 0);

    let run = ccxiu(&s, "stats").run();
    let total = parse(run.stdout.trim()).ok().and_then(|a| a.get("total").cloned());
    let field = |key: &str| total.as_ref().and_then(|t| t.get(key)).and_then(Value::as_i64);
    let want_calls = i64::try_from(calls).ok();
    if run.code != 0 || field("calls") != want_calls || field("tokens_saved") != Some(saved_sum) {
        let seen = format!("calls {:?}, tokens_saved {:?}", field("calls"), field("tokens_saved"));
        wrong.push(format!("stats sums {calls} calls, {saved_sum} tokens: {seen}\n{}", run.describe()));
    }
}

/// The record line for `label` credits `files` files with `baseline` baseline tokens.
fn record_is(wrong: &mut Vec<String>, label: &str, line: Option<&String>, files: usize, baseline: i64) {
    let record = line.and_then(|l| parse(l).ok());
    let got_files = record.as_ref().and_then(|r| r.get("files")).and_then(Value::as_array).map(Vec::len);
    let got_baseline = record.as_ref().and_then(|r| r.get("baseline_tokens")).and_then(Value::as_i64);
    if got_files != Some(files) || got_baseline != Some(baseline) {
        wrong.push(format!(
            "{label} record: want {files} files, baseline_tokens {baseline}; got {got_files:?}, {got_baseline:?}\n{line:?}"
        ));
    }
}

fn line_switch(wrong: &mut Vec<String>) {
    let s = Scratch::new("a9-line");
    for path in ["d0.txt", "on0.txt", "off0.txt"] {
        s.write(path, fixture().as_bytes());
    }
    let text_edit = |path: &str| ccxiu(&s, "edit-file").text().positional(path).arg("old_string", "token").arg("new_string", "TOKEN");
    line_is(wrong, "no session, no config", &text_edit("d0.txt").run(), false);
    line_is(wrong, "CCXIU_TOKENS_SAVED=1", &text_edit("on0.txt").env("CCXIU_TOKENS_SAVED", "1").run(), true);
    let config = s.home().join(".config/ccxiu");
    fs::create_dir_all(&config).unwrap_or_else(|e| panic!("create {}: {e}", config.display()));
    fs::write(config.join("config.toml"), "savings_line = true\n").unwrap_or_else(|e| panic!("write config: {e}"));
    let run = text_edit("off0.txt").env("CCXIU_TOKENS_SAVED", "0").run();
    line_is(wrong, "CCXIU_TOKENS_SAVED=0 over savings_line = true", &run, false);
}

/// A written text answer ending `next: ...`, with the tokens-saved line (N > 0) just before it when `on`.
fn line_is(wrong: &mut Vec<String>, label: &str, run: &Run, on: bool) {
    let lines: Vec<&str> = run.stdout.lines().collect();
    let saved_at = lines.iter().position(|l| l.starts_with(LINE_START));
    let ends_next = lines.last().is_some_and(|l| l.starts_with("next: "));
    let line_ok = match saved_at {
        None => !on,
        Some(i) => on && i + 2 == lines.len() && line_tokens(lines[i]).is_some_and(|n| n > 0),
    };
    if run.code != 0 || !ends_next || !line_ok {
        let want = if on { "printed just before next:" } else { "absent" };
        wrong.push(format!("{label}: line should be {want}\n{}", run.describe()));
    }
}

/// N in `[ccxiu] saved ≈ N tokens (estimate)`, read with or without thousands commas.
fn line_tokens(line: &str) -> Option<u64> {
    line.strip_prefix(LINE_START)?.strip_suffix(LINE_END)?.replace(',', "").parse().ok()
}

fn log_lines(log: &Path) -> Vec<String> {
    fs::read_to_string(log).unwrap_or_default().lines().filter(|l| !l.is_empty()).map(str::to_string).collect()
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
