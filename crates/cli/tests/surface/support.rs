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
        fs::remove_dir_all(&self.root).expect("remove scratch directory");
    }
}

// Split a JSON object or array at its top-level commas, leaving strings intact.
pub fn entries(json: &str, open: char, close: char) -> Vec<&str> {
    let json = json.trim();
    assert!(json.starts_with(open) && json.ends_with(close), "not JSON {open}{close}: {json}");
    let body = &json[1..json.len() - 1];
    let mut result = Vec::new();
    let (mut start, mut depth, mut quoted, mut escaped) = (0, 0_i32, false, false);
    for (index, ch) in body.char_indices() {
        if quoted {
            if escaped { escaped = false; }
            else if ch == '\\' { escaped = true; }
            else if ch == '"' { quoted = false; }
        } else {
            match ch {
                '"' => quoted = true,
                '{' | '[' => depth += 1,
                '}' | ']' => depth -= 1,
                ',' if depth == 0 => { result.push(body[start..index].trim()); start = index + 1; }
                _ => {}
            }
        }
    }
    assert!(!quoted && depth == 0, "invalid JSON: {json}");
    if !body.trim().is_empty() { result.push(body[start..].trim()); }
    result
}

pub fn field<'a>(json: &'a str, name: &str) -> &'a str {
    let key = format!("\"{name}\"");
    let matches: Vec<_> = entries(json, '{', '}').into_iter().filter_map(|entry| {
        let (found, value) = entry.split_once(':')?;
        (found.trim() == key).then_some(value.trim())
    }).collect();
    assert_eq!(matches.len(), 1, "missing or duplicate {name} in {json}");
    matches[0]
}
