use crate::report::report;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

pub struct Scratch {
    root: PathBuf,
    pub repo: PathBuf,
}

impl Scratch {
    pub fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "ccxiu-surface-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).expect("create scratch directory");
        let root = fs::canonicalize(&root).expect("canonicalize scratch directory");
        let repo = root.join("repo");
        fs::create_dir(&repo).expect("create scratch repo");
        fs::create_dir(root.join("home")).expect("create scratch home");
        fs::create_dir(root.join("empty-path")).expect("create empty PATH");
        Self { root, repo }
    }

    #[cfg(unix)]
    pub fn fake_ting(&self, command: &mut Command, answer: &str) {
        use std::os::unix::fs::PermissionsExt;
        let bin = self.root.join("ting-bin");
        fs::create_dir_all(&bin).unwrap();
        let script = bin.join("ccting");
        fs::write(&script, r##"#!/bin/sh
printf '%s\n' "$*" >> "$TING_CALLS"
case "$1" in
  --version) exit 0 ;;
  --help) printf 'Commands:\n  symbol\n  symbols-in\n  parse-check\n  changed\n  references\n  reachable\n  orphaned-by\n  module-path\n  imports\n  inline-check\n\n'; exit 0 ;;
  symbol|references|reachable|orphaned-by|module-path|imports|symbols-in|inline-check)
    cmd=$1
    shift 4
    key=$(/bin/echo "$*" | /usr/bin/tr '/: ' '___')
    if [ -n "$TING_DIR" ] && [ -f "$TING_DIR/$cmd-$key" ]; then
      /bin/cat "$TING_DIR/$cmd-$key"
    else
      case "$cmd" in
        symbol) printf '%s\n' "$TING_SYMBOL" ;;
        references) printf '%s\n' "$TING_REFERENCES" ;;
        reachable) printf '%s\n' "$TING_REACHABLE" ;;
        orphaned-by) printf '%s\n' "$TING_ORPHANED_BY" ;;
        module-path) printf '%s\n' "$TING_MODULE_PATH" ;;
        imports) printf '%s\n' "$TING_IMPORTS" ;;
        symbols-in) printf '%s\n' "$TING_SYMBOLS_IN" ;;
        inline-check) printf '%s\n' "$TING_INLINE_CHECK" ;;
      esac
    fi
    exit 0 ;;
  parse-check) /bin/cat > "$TING_INPUT"; printf '%s\n' "$TING_ANSWER"; exit 0 ;;
  changed) printf '%s\n' "$*" >> "$TING_CHANGED"; printf '%s\n' '{"accepted":[],"refused":[]}'; exit 0 ;;
  *) exit 1 ;;
esac
"##).unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        command.env("PATH", bin).env("TING_ANSWER", answer).env("TING_INPUT", self.root.join("ting-input"))
            .env("TING_CHANGED", self.root.join("ting-changed")).env("TING_CALLS", self.root.join("ting-calls"))
            .env_remove("TING_DIR").env_remove("TING_REFERENCES").env_remove("TING_REACHABLE").env_remove("TING_ORPHANED_BY")
            .env_remove("TING_MODULE_PATH").env_remove("TING_IMPORTS").env_remove("TING_SYMBOLS_IN").env_remove("TING_INLINE_CHECK");
    }

    pub fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ccxiu"));
        command.current_dir(&self.repo).env("PATH", self.root.join("empty-path"));
        for key in ["CODETEAM_SESSION", "CCXIU_TOKENS_SAVED", "CODETEAM_ZONE_WALLS", "CODECHI_REPO", "CODECHI_FORMAT"] {
            command.env_remove(key);
        }
        for key in ["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"] {
            command.env(key, self.root.join("home"));
        }
        for (key, path) in [
            ("XDG_CONFIG_HOME", ".config"),
            ("XDG_STATE_HOME", ".local/state"),
            ("XDG_DATA_HOME", ".local/share"),
            ("XDG_CACHE_HOME", ".cache"),
        ] {
            command.env(key, self.root.join("home").join(path));
        }
        command
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(reason) = crate::containment::contained(&self.root, &self.root.join("home"), "ccxiu-surface-") {
            report(&format!("Scratch teardown refused; folder kept: {}\n{reason}", self.root.display()));
            return;
        }
        if let Err(e) = fs::remove_dir_all(&self.root) {
            report(&format!("could not remove {}: {e}", self.root.display()));
        }
    }
}

pub struct NoMoot;

impl cli::MootRunner for NoMoot {
    fn locate(&self, _: &dyn Fn(&str) -> Option<String>) -> Option<std::path::PathBuf> {
        None
    }

    fn run(&self, _: &std::path::Path, _: &[String], _: std::time::Instant) -> bool {
        false
    }
}

#[cfg(test)]
#[path = "drop_tests.rs"]
mod drop_tests;
