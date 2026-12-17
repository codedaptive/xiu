use super::Scratch;
use std::fs;
use std::ops::Deref;
use std::path::Path;
use std::process::Command;

const FOLDERS: [&str; 2] = [".ccting", ".codegraph"];

pub struct TingIndex {
    scratch: Option<Scratch>,
}

impl TingIndex {
    pub fn init(scratch: Scratch) -> TingIndex {
        let index = TingIndex { scratch: Some(scratch) };
        let mut command = Command::new("ccting");
        super::scratch_env::scratch_env(&mut command, index.home());
        let out = command.args(["init", "-y"]).arg(index.repo()).output().expect("run ccting init");
        assert!(out.status.success(), "ccting init: {}", String::from_utf8_lossy(&out.stderr));
        index
    }
}

impl Deref for TingIndex {
    type Target = Scratch;

    fn deref(&self) -> &Scratch {
        self.scratch.as_ref().expect("active Ting index")
    }
}

impl Drop for TingIndex {
    fn drop(&mut self) {
        let Some(scratch) = self.scratch.take() else { return };
        let repo = scratch.repo();
        let mut problems = Vec::new();
        let mut command = Command::new("ccting");
        super::scratch_env::scratch_env(&mut command, scratch.home());
        match command.args(["uninit", "-f"]).arg(repo).output() {
            Err(e) => problems.push(format!("run ccting uninit: {e}")),
            Ok(out) if !out.status.success() => {
                problems.push(format!("ccting uninit {}: {}", out.status, String::from_utf8_lossy(&out.stderr)));
            }
            Ok(_) => {}
        }
        check_folders(repo, "after uninit", &mut problems);
        check_registration(repo, scratch.home(), &mut problems);
        check_folders(repo, "after project list", &mut problems);
        problems.extend(super::teardown_problems::teardown_problems(scratch.home()));
        let lsof = check_handles(repo, &mut problems);
        if problems.is_empty() {
            return;
        }

        let mut evidence = format!("{}\n{}\nlsof:\n{lsof}\n", repo.display(), problems.join("\n"));
        for folder in FOLDERS {
            if let Ok(pid) = fs::read(repo.join(folder).join("writer.pid")) {
                evidence.push_str(&format!("{folder}/writer.pid: {}\n", String::from_utf8_lossy(&pid)));
            }
        }
        let path = repo.with_file_name("ting-teardown-evidence.txt");
        if let Err(e) = fs::write(&path, &evidence) {
            evidence.push_str(&format!("write {}: {e}", path.display()));
        }
        eprintln!("Ting teardown failed ({}):\n{evidence}", path.display());
        std::mem::forget(scratch);
        if !std::thread::panicking() {
            panic!("Ting teardown failed: {evidence}");
        }
    }
}

fn check_folders(repo: &Path, when: &str, problems: &mut Vec<String>) {
    for folder in FOLDERS {
        if repo.join(folder).exists() {
            problems.push(format!("{folder} exists {when}"));
        }
    }
}

fn check_handles(repo: &Path, problems: &mut Vec<String>) -> String {
    let out = match Command::new("lsof").arg("+D").arg(repo).output() {
        Ok(out) => out,
        Err(e) => {
            if !cfg!(windows) {
                problems.push(format!("run lsof: {e}: open index handles not checked"));
            }
            return String::new();
        }
    };
    let text = format!("{}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    for line in text.lines() {
        if line.contains("/.ccting") || line.contains("/.codegraph") {
            problems.push(format!("open index: {line}"));
        }
    }
    text
}

fn check_registration(repo: &Path, home: &Path, problems: &mut Vec<String>) {
    let mut command = Command::new("ccting");
    super::scratch_env::scratch_env(&mut command, home);
    match command.args(["project", "list"]).output() {
        Err(e) => problems.push(format!("run ccting project list: {e}")),
        Ok(out) if !out.status.success() => {
            problems.push(format!("ccting project list {}: {}", out.status, String::from_utf8_lossy(&out.stderr)));
        }
        Ok(out) => {
            let repo = repo.to_string_lossy();
            let plain = repo.strip_prefix(r"\\?\").unwrap_or(&repo);
            if String::from_utf8_lossy(&out.stdout).contains(plain) {
                problems.push("scratch repository still registered with Ting".to_string());
            }
        }
    }
}
