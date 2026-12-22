use super::{
    event_memory, file_moot_memories, moot_days_path, moot_switch, moot_variable_decides,
    root_id, summary_due, summary_memory, MootContext, MootRunner,
};
use crate::answer::Answer;
use crate::savings::{plain_session, read_savings_config, savings_paths, sum_day, utc_timestamp};
use std::path::Path;
use std::time::{Duration, Instant};

pub fn moot_after_call(
    disk: &dyn files::Disk,
    answer: &Answer,
    exit: i32,
    repo: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now_secs: u64,
    runner: &dyn MootRunner,
) {
    let variable = env("CCXIU_MOOT");
    let enabled = moot_variable_decides(variable.as_deref()).unwrap_or_else(|| {
        let config = savings_paths(env).and_then(|(path, _)| read_savings_config(disk, &path, &mut |_| {}).moot);
        moot_switch(None, config)
    });
    if !enabled {
        return;
    }
    let Some(program) = runner.locate(env) else { return };
    let root = repo.to_string_lossy();
    let context = MootContext {
        time: utc_timestamp(now_secs),
        repository: root_id(&root),
        session: plain_session(env("CODETEAM_SESSION").as_deref()).map(str::to_owned),
    };
    let day = &utc_timestamp(now_secs.saturating_sub(86_400))[..10];
    let due = moot_days_path(env).filter(|path| {
        summary_due(&read_text(disk, path), day, &context.repository)
    });
    let mut memories = Vec::new();
    if let Some(path) = &due {
        let old = read_text(disk, &path.with_file_name("savings.jsonl.1"));
        let current = read_text(disk, &path.with_file_name("savings.jsonl"));
        let summary = sum_day(&(old + "\n" + &current), &root, day);
        if !summary.calls.is_empty() {
            memories.push(summary_memory(day, &summary, &context));
        }
    }
    memories.extend(event_memory(answer, exit, &context));
    if !memories.is_empty() {
        let deadline = Instant::now() + Duration::from_secs(5);
        file_moot_memories(&memories, &context.repository, &program, runner, deadline, &Instant::now);
    }
    if let Some(path) = due {
        record_day(disk, &path, day, &context.repository);
    }
}

fn read_text(disk: &dyn files::Disk, path: &Path) -> String {
    disk.read(path).ok().and_then(|bytes| String::from_utf8(bytes).ok()).unwrap_or_default()
}

fn record_day(disk: &dyn files::Disk, path: &Path, day: &str, repository: &str) {
    if let Some(parent) = path.parent() {
        let _ = disk.create_dir_all(parent);
    }
    let _ = disk.append(path, format!("{day} {repository}\n").as_bytes());
}
