// codechi:test zit
use std::collections::HashMap;
use std::fs;

use cli::{Answer, FileChange, Outcome, Savings, Verb};
use edits::LinesChanged;
use serde_json::{json, Value};

use super::support::{NoMoot, Scratch};

#[derive(Clone, Copy)]
enum Case {
    NoSession,
    InvalidSession,
    First,
    Created,
    Repeat,
    NewSession,
    TenFiles,
    SwitchOff,
    SessionlessRepeat,
    ConfigOn,
    EnvOn,
    EnvOffConfigOn,
    Planned,
    Refused,
    Repeated,
    Undo,
    BadConfig,
    Rotation,
    BelowRotation,
    OlderKey,
    #[cfg(unix)]
    UnreadableConfig,
    #[cfg(unix)]
    Symlink,
}

fn count_savings(case: Case) {
    let scratch = Scratch::new();
    let home = scratch.repo.parent().unwrap().join("home");
    let log = home.join(".local/state/ccxiu/savings.jsonl");
    let config = home.join(".config/ccxiu/config.toml");
    let count = if matches!(case, Case::TenFiles) { 10 } else { 1 };
    let files = (0..count)
        .map(|index| {
            let path = format!("file{index}.txt");
            let created = matches!(case, Case::Created);
            FileChange {
                path,
                old_hash: (!created).then(|| "old-hash".into()),
                old_chars: if created { 0 } else { 40 },
                new_hash: None,
                lines_changed: LinesChanged(None),
                eol: None,
            }
        })
        .collect();
    let answer = Answer {
        verb: match case {
            Case::Undo => Verb::Undo,
            _ => Verb::Write,
        },
        outcome: match case {
            Case::Planned => Outcome::Planned,
            Case::Refused => Outcome::Refused,
            _ => Outcome::Written,
        },
        files,
        batch_id: None,
        reason: None,
        candidates: vec![],
        unverified: Vec::new(),
        chain: Vec::new(),
        removed: Vec::new(),
        recovered: Vec::new(),
        kept: Vec::new(),
        next: String::new(),
        tokens_saved: 0,
        repeated: matches!(case, Case::Repeated),
        kind: None,
        ting_told: true,
        parse_checked: true,
    };
    let mut vars = HashMap::from([
        ("HOME", home.to_string_lossy().into_owned()),
        ("USERPROFILE", home.to_string_lossy().into_owned()),
    ]);
    if !matches!(case, Case::NoSession | Case::SessionlessRepeat | Case::ConfigOn | Case::EnvOn | Case::EnvOffConfigOn) {
        vars.insert("CODETEAM_SESSION", if matches!(case, Case::InvalidSession) { "a/b" } else { "session-one" }.into());
    }
    if matches!(case, Case::EnvOn | Case::EnvOffConfigOn) {
        vars.insert("CCXIU_TOKENS_SAVED", if matches!(case, Case::EnvOn) { "1" } else { "0" }.into());
    }
    if matches!(case, Case::SwitchOff | Case::ConfigOn | Case::EnvOffConfigOn | Case::BadConfig) {
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        let contents = match case {
            Case::SwitchOff => "savings_line = false\n",
            Case::ConfigOn | Case::EnvOffConfigOn => "savings_line = true\n",
            _ => "state = false\n",
        };
        fs::write(&config, contents).unwrap();
    }
    let older_log = log.with_file_name("savings.jsonl.1");
    if matches!(case, Case::Rotation | Case::BelowRotation | Case::OlderKey) {
        fs::create_dir_all(log.parent().unwrap()).unwrap();
        if matches!(case, Case::Rotation) {
            fs::write(&log, vec![b'x'; 16 * 1024 * 1024]).unwrap();
            fs::write(&older_log, "old backup").unwrap();
        } else if matches!(case, Case::BelowRotation) {
            fs::write(&log, vec![b'x'; 16 * 1024 * 1024 - 1]).unwrap();
        } else {
            let file = scratch.repo.join("file0.txt");
            fs::write(&older_log, format!("{{\"session\":\"session-one\",\"files\":[{:?}]}}\n", file.to_string_lossy())).unwrap();
        }
    }
    #[cfg(unix)]
    if matches!(case, Case::UnreadableConfig) {
        use std::os::unix::fs::PermissionsExt;
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "savings_line = false\n").unwrap();
        fs::set_permissions(config.parent().unwrap(), fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read_dir(config.parent().unwrap()).is_ok() {
            fs::set_permissions(config.parent().unwrap(), fs::Permissions::from_mode(0o700)).unwrap();
            return;
        }
    }
    #[cfg(unix)]
    let target = if matches!(case, Case::Symlink) {
        let target = home.join("target");
        fs::write(&target, "untouched").unwrap();
        fs::create_dir_all(log.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&target, &log).unwrap();
        Some(target)
    } else {
        None
    };

    let mut warnings = Vec::new();
    let result = cli::count_savings(&files::RealDisk, &answer, 8, &scratch.repo, &|key| vars.get(key).cloned(), 0, &mut |w| warnings.push(w));
    #[cfg(unix)]
    if matches!(case, Case::UnreadableConfig) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(config.parent().unwrap(), fs::Permissions::from_mode(0o700)).unwrap();
    }
    let expected = if matches!(case, Case::TenFiles) {
        Savings { baseline_tokens: 80, output_tokens: 2, saved: 78 }
    } else if matches!(case, Case::Created | Case::OlderKey | Case::Planned | Case::Refused | Case::Repeated | Case::Undo) {
        Savings { baseline_tokens: 0, output_tokens: 2, saved: 0 }
    } else {
        Savings { baseline_tokens: 10, output_tokens: 2, saved: 8 }
    };
    let line_on = !matches!(case, Case::NoSession | Case::InvalidSession | Case::SessionlessRepeat | Case::SwitchOff | Case::EnvOffConfigOn);
    assert_eq!(result, (expected, line_on));
    #[cfg(unix)]
    let unreadable = matches!(case, Case::UnreadableConfig);
    #[cfg(not(unix))]
    let unreadable = false;
    if matches!(case, Case::BadConfig) {
        assert_eq!(warnings, ["ccxiu: ignoring ~/.config/ccxiu/config.toml: unknown key `state`"]);
    } else if unreadable {
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].starts_with("ccxiu: ignoring ~/.config/ccxiu/config.toml:"));
    } else {
        assert!(warnings.is_empty());
    }
    #[cfg(unix)]
    if let Some(target) = target {
        assert_eq!(fs::read_to_string(target).unwrap(), "untouched");
        return;
    }
    if matches!(case, Case::Rotation) {
        assert_eq!(fs::metadata(&older_log).unwrap().len(), 16_777_216);
        assert_eq!(fs::read(&older_log).unwrap(), vec![b'x'; 16 * 1024 * 1024]);
    }
    let text = fs::read_to_string(&log).unwrap();
    let text = if matches!(case, Case::BelowRotation) {
        assert!(!older_log.exists());
        let (old, appended) = text.split_at(16 * 1024 * 1024 - 1);
        assert_eq!(old.as_bytes(), vec![b'x'; 16 * 1024 * 1024 - 1]);
        appended
    } else {
        &text
    };
    assert!(text.ends_with('\n'));
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), 1);
    let sessionless = matches!(case, Case::NoSession | Case::InvalidSession | Case::SessionlessRepeat | Case::ConfigOn | Case::EnvOn | Case::EnvOffConfigOn);
    let first = serde_json::from_str::<Value>(lines[0]).expect("JSON savings record");
    assert_eq!(first.get("session").expect("session in record"), &json!(if sessionless { "" } else { "session-one" }));
    if matches!(case, Case::Created | Case::OlderKey | Case::Planned | Case::Refused | Case::Repeated | Case::Undo) {
        assert_eq!(first.get("baseline_tokens").expect("baseline_tokens in record"), &json!(0));
    }
    let paths = first.get("files").expect("files in record").as_array().expect("files array");
    let credited = match case { Case::TenFiles => 8, Case::OlderKey | Case::Planned | Case::Refused | Case::Repeated | Case::Undo => 0, _ => 1 };
    let expected_paths: Vec<_> = answer.files.iter().take(credited)
        .map(|file| json!(scratch.repo.join(&file.path).to_string_lossy())).collect();
    assert_eq!(paths, &expected_paths);

    if matches!(case, Case::Undo) {
        let write = Answer { verb: Verb::Write, ..answer.clone() };
        let again = cli::count_savings(&files::RealDisk, &write, 8, &scratch.repo, &|key| vars.get(key).cloned(), 0, &mut |w| warnings.push(w));
        assert_eq!(again, (Savings { baseline_tokens: 10, output_tokens: 2, saved: 8 }, true));
        let after = fs::read_to_string(&log).unwrap();
        let lines: Vec<_> = after.lines().collect();
        assert_eq!(lines.len(), 2);
        let second = serde_json::from_str::<Value>(lines[1]).expect("JSON savings record");
        assert_eq!(second.get("session").expect("session in record"), &json!("session-one"));
        assert_eq!(second.get("baseline_tokens").expect("baseline_tokens in record"), &json!(10));
        assert_eq!(second.get("files").expect("files in record").as_array().expect("files array"),
            &[json!(scratch.repo.join("file0.txt").to_string_lossy())]);
    }
    if matches!(case, Case::Repeat | Case::NewSession | Case::Created | Case::SessionlessRepeat) {
        if matches!(case, Case::NewSession) {
            vars.insert("CODETEAM_SESSION", "session-two".into());
        }
        let again = cli::count_savings(&files::RealDisk, &answer, 8, &scratch.repo, &|key| vars.get(key).cloned(), 0, &mut |w| warnings.push(w));
        let after = fs::read_to_string(&log).unwrap();
        let lines: Vec<_> = after.lines().collect();
        assert_eq!(lines.len(), 2);
        let second = serde_json::from_str::<Value>(lines[1]).expect("JSON savings record");
        let paths = second.get("files").expect("files in record").as_array().expect("files array");
        if matches!(case, Case::Repeat | Case::Created) {
            assert_eq!(again, (Savings { baseline_tokens: 0, output_tokens: 2, saved: 0 }, true));
            assert_eq!(lines[0], text.trim_end_matches('\n'));
            assert_eq!(second.get("session").expect("session in record"), &json!("session-one"));
            assert_eq!(second.get("baseline_tokens").expect("baseline_tokens in record"), &json!(0));
            assert_eq!(second.get("output_tokens").expect("output_tokens in record"), &json!(2));
            assert!(paths.is_empty());
        } else {
            assert_eq!(again, (expected, !matches!(case, Case::SessionlessRepeat)));
            let session = if matches!(case, Case::SessionlessRepeat) { "" } else { "session-two" };
            assert_eq!(second.get("session").expect("session in record"), &json!(session));
            assert_eq!(paths, &expected_paths);
        }
        assert!(warnings.is_empty());
    }
}

macro_rules! savings_rows {
    ($( $name:ident => $case:ident ),* $(,)?) => {
        $(#[test] fn $name() { count_savings(Case::$case); })*
    };
}

savings_rows! {
    no_session => NoSession,
    invalid_session => InvalidSession,
    first_file => First,
    created => Created,
    repeat_in_session => Repeat,
    same_file_new_session => NewSession,
    ten_files => TenFiles,
    switch_off => SwitchOff,
    sessionless_repeat => SessionlessRepeat,
    line_on_by_config => ConfigOn,
    line_on_by_env => EnvOn,
    env_off_beats_config_on => EnvOffConfigOn,
    planned => Planned,
    refused => Refused,
    repeated_batch => Repeated,
    undo => Undo,
    bad_config => BadConfig,
    rotation => Rotation,
    below_rotation => BelowRotation,
    older_key => OlderKey,
}

#[cfg(unix)]
savings_rows! {
    unreadable_config => UnreadableConfig,
    symlink_log => Symlink,
}

#[derive(Clone, Copy)]
enum StatsCase { Text, JsonAfter, JsonBefore, Hours, Date, BadSince, Empty, Tie, BadLine }

fn stats(case: StatsCase) {
    const NOW: u64 = 1_768_003_200;
    let scratch = Scratch::new();
    let home = scratch.repo.parent().unwrap().join("home");
    let log = home.join(".local/state/ccxiu/savings.jsonl");
    if !matches!(case, StatsCase::Empty | StatsCase::BadSince) {
        fs::create_dir_all(log.parent().unwrap()).unwrap();
        let line = |time, folder, baseline, output| format!(
            "{{\"time\":\"{}\",\"folder\":\"{}\",\"verb\":\"write\",\"baseline_tokens\":{},\"output_tokens\":{},\"session\":\"\",\"files\":[]}}\n",
            cli::utc_timestamp(time), folder, baseline, output
        );
        if matches!(case, StatsCase::Tie) {
            fs::write(&log, format!("{}{}", line(NOW, "/beta", 1000, 100), line(NOW, "/alpha", 1000, 100))).unwrap();
        } else {
            fs::write(log.with_file_name("savings.jsonl.1"), format!("{}{}",
                line(NOW - 7 * 86400, "/alpha", 1500, 100),
                line(NOW - 8 * 86400, "/alpha", 9100, 100))).unwrap();
            let bad_lines = if matches!(case, StatsCase::BadLine) {
                format!("not json\n{{\"time\":\"{}\",\"folder\":\"/alpha\",\"output_tokens\":100}}\n", cli::utc_timestamp(NOW))
            } else {
                String::new()
            };
            fs::write(&log, format!("{}{}{}{}",
                line(NOW - 86400, "/alpha", 200, 100),
                bad_lines,
                line(NOW, "/beta", 1000, 100),
                line(NOW, "/beta", 1, 10))).unwrap();
        }
    }
    let args: &[&str] = match case {
        StatsCase::Text => &["--repo", "/no-such-ccxiu-repo", "stats"],
        StatsCase::JsonAfter | StatsCase::BadLine => &["stats", "--json"],
        StatsCase::JsonBefore => &["--json", "stats"],
        StatsCase::Hours => &["stats", "--since", "24h", "--json"],
        StatsCase::Date => &["stats", "--since", "2026-01-09", "--json"],
        StatsCase::BadSince => &["stats", "--since", "yesterday"],
        StatsCase::Empty => &["stats", "--json"],
        StatsCase::Tie => &["stats", "--json"],
    };
    let words: Vec<String> = args.iter().map(|s| (*s).into()).collect();
    let home = home.to_string_lossy().into_owned();
    let env = |key: &str| match key { "HOME" | "USERPROFILE" => Some(home.clone()), _ => None };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let host = cli::Host { disk: &files::RealDisk, env: &env, now_secs: &|| NOW, moot: &NoMoot, stop: None };
    let code = cli::run_main(
        &words, &host, &ting::FakeTing::default(), &scratch.repo.join("missing"), &mut &b""[..], &mut stdout, &mut stderr,
    );
    if matches!(case, StatsCase::BadSince) {
        assert_eq!(code, 2);
        return;
    }
    assert_eq!(code, 0, "{}", String::from_utf8_lossy(&stderr));
    let text = std::str::from_utf8(&stdout).unwrap();
    if matches!(case, StatsCase::Text) {
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 6);
        assert_eq!(lines[0], "stats: tokens saved since 2026-01-03T00:00:00Z (estimates)");
        assert_eq!(lines[1], "/alpha: 2 calls, 1,500 tokens saved");
        assert_eq!(lines[2], "/beta: 2 calls, 900 tokens saved");
        assert_eq!(lines[3], "total: 4 calls, 2,400 tokens saved");
        assert!(lines[4].starts_with("estimate: "));
        assert!(lines[5].starts_with("next: "));
        return;
    }
    assert_eq!(text.lines().count(), 1);
    let stats = serde_json::from_str::<Value>(text).expect("JSON stats");
    let since = if matches!(case, StatsCase::Hours | StatsCase::Date) { "2026-01-09T00:00:00Z" } else { "2026-01-03T00:00:00Z" };
    assert_eq!(stats.get("since").expect("since in stats"), &json!(since));
    let repos = stats.get("repos").expect("repos in stats").as_array().expect("repos array");
    let expected: &[(&str, u64, u64)] = match case {
        StatsCase::Empty => &[],
        StatsCase::Hours | StatsCase::Date => &[("/beta", 2, 900), ("/alpha", 1, 100)],
        StatsCase::Tie => &[("/alpha", 1, 900), ("/beta", 1, 900)],
        _ => &[("/alpha", 2, 1500), ("/beta", 2, 900)],
    };
    assert_eq!(repos.len(), expected.len());
    for (repo, (name, calls, saved)) in repos.iter().zip(expected) {
        assert_eq!(repo.get("repo").expect("repo in repo"), &json!(name));
        assert_eq!(repo.get("calls").expect("calls in repo"), &json!(calls));
        assert_eq!(repo.get("tokens_saved").expect("tokens_saved in repo"), &json!(saved));
    }
    let (calls, saved) = match case {
        StatsCase::Empty => (0, 0),
        StatsCase::Hours | StatsCase::Date => (3, 1000),
        StatsCase::Tie => (2, 1800),
        _ => (4, 2400),
    };
    let total = stats.get("total").expect("total in stats");
    assert_eq!(total.get("calls").expect("calls in total"), &json!(calls));
    assert_eq!(total.get("tokens_saved").expect("tokens_saved in total"), &json!(saved));
    assert_eq!(
        stats.get("estimate").expect("estimate in stats"),
        &json!("characters / 4 of each changed file the agent did not have to read (at most 8 files a call, each once per named session), less the answer's own size")
    );
}

macro_rules! stats_rows {
    ($( $name:ident => $case:ident ),* $(,)?) => {
        $(#[test] fn $name() { stats(StatsCase::$case); })*
    };
}

stats_rows! {
    stats_text => Text,
    stats_json_after => JsonAfter,
    stats_bad_line => BadLine,
    stats_json_before => JsonBefore,
    stats_since_hours => Hours,
    stats_since_date => Date,
    stats_invalid_since => BadSince,
    stats_empty_home => Empty,
    stats_tie_order => Tie,
}
