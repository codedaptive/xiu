//! One ccxiu command line under construction, and running it in the scratch repository with the session's
//! variables removed and home redirected.

use super::binary::binary;
use super::run::Run;
use super::scratch::Scratch;
use std::process::Command;

/// Built by `ccxiu`; its fields are set there.
pub struct Call<'a> {
    pub(super) scratch: &'a Scratch,
    pub(super) verb: String,
    pub(super) flags: Vec<String>,
    pub(super) args: Vec<String>,
    pub(super) env: Vec<(String, String)>,
    pub(super) json: bool,
}

impl<'a> Call<'a> {
    /// A spec argument by its snake_case name, passed as `--<kebab-name> <value>`.
    pub fn arg(mut self, name: &str, value: &str) -> Self {
        self.args.push(format!("--{}", name.replace('_', "-")));
        self.args.push(value.to_string());
        self
    }

    /// The verb's main argument (a path, symbol or batch id). Arguments keep the order given, so call this first.
    pub fn positional(mut self, value: &str) -> Self {
        self.args.push(value.to_string());
        self
    }

    pub fn flag(mut self, flag: &str) -> Self {
        self.flags.push(flag.to_string());
        self
    }

    /// Extra environment, applied after those settings, so it may override PATH or anything else.
    pub fn env(mut self, key: &str, value: &str) -> Self {
        self.env.push((key.to_string(), value.to_string()));
        self
    }

    /// Asks for the text answer: `--json` is left off. Only a text answer can carry the tokens-saved line.
    pub fn text(mut self) -> Self {
        self.json = false;
        self
    }

    pub fn run(self) -> Run {
        let bin = binary().unwrap_or_else(|| panic!("ccxiu is not built (CARGO_BIN_EXE_ccxiu unset at compile time)"));
        let repo = self.scratch.repo().to_string_lossy().into_owned();
        // The command-line form: `ccxiu --json --repo <repo> <verb> <main argument>
        // --<kebab-name> <value> ...`, without `--json` after `text`. The main argument is positional: the path
        // for edit-file and write, the symbol for edit, the batch id for undo; batch takes its items as
        // `--items <JSON array>`. Flags such as --dry-run go right after the verb.
        let mut argv = if self.json { vec!["--json".to_string()] } else { Vec::new() };
        argv.extend(["--repo".to_string(), repo]);
        if !self.verb.is_empty() {
            argv.push(self.verb);
        }
        argv.extend(self.flags);
        argv.extend(self.args);

        let mut cmd = Command::new(bin);
        cmd.args(&argv).current_dir(self.scratch.repo());
        // Zone walls would refuse scratch writes; a session switches the savings line on, but recording happens either way.
        // Remove the line switch and batch stop hook as well as the session's Code Chi variables.
        for key in ["CODETEAM_SESSION", "CCXIU_TOKENS_SAVED", "CODETEAM_ZONE_WALLS", "CODECHI_REPO", "CODECHI_FORMAT", "XIU_TEST_STOP_AFTER"] {
            cmd.env_remove(key);
        }
        // Never the user's real configuration or state: home and the XDG folders point into the scratch home.
        let home = self.scratch.home();
        for key in ["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"] {
            cmd.env(key, home);
        }
        cmd.env("XDG_CONFIG_HOME", home.join(".config"))
            .env("XDG_STATE_HOME", home.join(".local/state"))
            .env("XDG_DATA_HOME", home.join(".local/share"))
            .env("XDG_CACHE_HOME", home.join(".cache"))
            .env("CODECHI_NO_COLOR", "1");
        cmd.envs(self.env);

        let out = cmd.output().unwrap_or_else(|e| panic!("run {bin}: {e}"));
        Run {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }
}
