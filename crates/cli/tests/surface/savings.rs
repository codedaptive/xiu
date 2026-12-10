use std::collections::HashMap;
use std::fs;

use cli::{Answer, FileChange, Outcome, Savings, Verb};
use edits::LinesChanged;

use super::support::{entries, field, Scratch};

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
    StateOff,
    Planned,
    BadConfig,
    Rotation,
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
        verb: Verb::Write,
        outcome: if matches!(case, Case::Planned) { Outcome::Planned } else { Outcome::Written },
        files,
        batch_id: None,
        reason: None,
        candidates: vec![],
        recovered: None,
        next: String::new(),
        tokens_saved: 0,
    };
    let mut vars = HashMap::from([
        ("HOME", home.to_string_lossy().into_owned()),
        ("USERPROFILE", home.to_string_lossy().into_owned()),
    ]);
    if !matches!(case, Case::NoSession) {
        vars.insert("CODETEAM_SESSION", if matches!(case, Case::InvalidSession) { "a/b" } else { "session-one" }.into());
    }
    if matches!(case, Case::SwitchOff | Case::StateOff | Case::BadConfig) {
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        let contents = match case {
            Case::SwitchOff => "savings_line = false\n",
            Case::StateOff => "state = false\n",
            _ => "not toml\n",
        };
        fs::write(&config, contents).unwrap();
    }
    let older_log = log.with_file_name("savings.jsonl.1");
    if matches!(case, Case::Rotation | Case::OlderKey) {
        fs::create_dir_all(log.parent().unwrap()).unwrap();
        if matches!(case, Case::Rotation) {
            fs::write(&log, vec![b'x'; 16 * 1024 * 1024]).unwrap();
            fs::write(&older_log, "old backup").unwrap();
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
    let result = cli::count_savings(&answer, 8, &scratch.repo, &|key| vars.get(key).cloned(), 0, &mut |w| warnings.push(w));
    #[cfg(unix)]
    if matches!(case, Case::UnreadableConfig) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(config.parent().unwrap(), fs::Permissions::from_mode(0o700)).unwrap();
    }
    if matches!(case, Case::NoSession | Case::InvalidSession | Case::StateOff | Case::Planned | Case::OlderKey) {
        assert_eq!(result, None);
        assert!(!log.exists());
        assert!(warnings.is_empty());
        return;
    }
    let expected = if matches!(case, Case::TenFiles) {
        Savings { files: 8, baseline_tokens: 80, output_tokens: 2, saved: 78, percent: 97 }
    } else if matches!(case, Case::Created) {
        Savings { files: 1, baseline_tokens: 0, output_tokens: 2, saved: 0, percent: 0 }
    } else {
        Savings { files: 1, baseline_tokens: 10, output_tokens: 2, saved: 8, percent: 80 }
    };
    assert_eq!(result, Some((expected, !matches!(case, Case::SwitchOff))));
    #[cfg(unix)]
    let unreadable = matches!(case, Case::UnreadableConfig);
    #[cfg(not(unix))]
    let unreadable = false;
    if matches!(case, Case::BadConfig) || unreadable {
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
    assert!(text.ends_with('\n'));
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), 1);
    assert_eq!(field(lines[0], "session"), "\"session-one\"");
    if matches!(case, Case::Created) {
        assert_eq!(field(lines[0], "baseline_tokens"), "0");
    }
    let paths = entries(field(lines[0], "files"), '[', ']');
    let expected_paths: Vec<_> = answer.files.iter().take(expected.files)
        .map(|file| format!("{:?}", scratch.repo.join(&file.path).to_string_lossy())).collect();
    assert_eq!(paths, expected_paths);

    if matches!(case, Case::Repeat | Case::NewSession | Case::Created) {
        if matches!(case, Case::NewSession) {
            vars.insert("CODETEAM_SESSION", "session-two".into());
        }
        let again = cli::count_savings(&answer, 8, &scratch.repo, &|key| vars.get(key).cloned(), 0, &mut |w| warnings.push(w));
        if matches!(case, Case::Repeat | Case::Created) {
            assert_eq!(again, None);
            assert_eq!(fs::read_to_string(&log).unwrap(), text);
        } else {
            assert_eq!(again, Some((expected, true)));
            let after = fs::read_to_string(&log).unwrap();
            let lines: Vec<_> = after.lines().collect();
            assert_eq!(lines.len(), 2);
            assert_eq!(field(lines[1], "session"), "\"session-two\"");
            assert_eq!(entries(field(lines[1], "files"), '[', ']'), expected_paths);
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
    state_off => StateOff,
    planned => Planned,
    bad_config => BadConfig,
    rotation => Rotation,
    older_key => OlderKey,
}

#[cfg(unix)]
savings_rows! {
    unreadable_config => UnreadableConfig,
    symlink_log => Symlink,
}
