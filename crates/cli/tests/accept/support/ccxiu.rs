//! Runs the built ccxiu in a scratch repository with the session's variables removed and home redirected, and
//! reads what it answered.

use super::json::{parse, Json};
use super::scratch::Scratch;
use std::process::Command;

/// The built binary's path. `option_env!` rather than `env!`: the target still compiles when the package has no
/// `ccxiu` binary target, and then every item reports "not run".
pub fn binary() -> Option<&'static str> {
    option_env!("CARGO_BIN_EXE_ccxiu")
}

/// One ccxiu command line under construction.
pub struct Call<'a> {
    scratch: &'a Scratch,
    verb: String,
    flags: Vec<String>,
    args: Vec<String>,
    env: Vec<(String, String)>,
}

pub fn ccxiu<'a>(scratch: &'a Scratch, verb: &str) -> Call<'a> {
    Call { scratch, verb: verb.to_string(), flags: Vec::new(), args: Vec::new(), env: Vec::new() }
}

impl<'a> Call<'a> {
    /// A spec argument by its snake_case name, passed as `--<kebab-name> <value>`.
    pub fn arg(mut self, name: &str, value: &str) -> Self {
        self.args.push(format!("--{}", name.replace('_', "-")));
        self.args.push(value.to_string());
        self
    }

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

    pub fn run(self) -> Run {
        let bin = binary().unwrap_or_else(|| panic!("ccxiu is not built (CARGO_BIN_EXE_ccxiu unset at compile time)"));
        let repo = self.scratch.repo().to_string_lossy().into_owned();
        // The spec names the arguments but not their command-line form; this helper's pick is
        // `ccxiu --json --repo <repo> <verb> <flags in order> <args and positionals in the order given>`.
        let mut argv = vec!["--json".to_string(), "--repo".to_string(), repo];
        if !self.verb.is_empty() {
            argv.push(self.verb);
        }
        argv.extend(self.flags);
        argv.extend(self.args);

        let mut cmd = Command::new(bin);
        cmd.args(&argv).current_dir(self.scratch.repo());
        // Never the user's real configuration or state: home and the XDG folders point into the scratch home.
        // The running session's codeteam and Code Chi variables, and the batch stop hook, are removed: zone walls
        // would refuse writes in the scratch repository, and a session would count tokens saved.
        for key in ["CODETEAM_SESSION", "CODETEAM_ZONE_WALLS", "CODECHI_REPO", "CODECHI_FORMAT", "XIU_TEST_STOP_AFTER"] {
            cmd.env_remove(key);
        }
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

/// What one ccxiu run gave back. `code` is -1 when the process was ended by a signal.
pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    pub fn describe(&self) -> String {
        format!("exit {}\nstdout: {}\nstderr: {}", self.code, self.stdout, self.stderr)
    }

    pub fn answer(&self) -> Json {
        parse(self.stdout.trim()).unwrap_or_else(|e| panic!("stdout is not one JSON object ({e})\n{}", self.describe()))
    }

    pub fn outcome(&self) -> String {
        self.field_str(&self.answer(), "outcome")
    }

    pub fn files(&self) -> Vec<Json> {
        self.answer().get("files").and_then(Json::as_array).map(<[Json]>::to_vec).unwrap_or_default()
    }

    pub fn new_hash(&self, index: usize) -> String {
        let files = self.files();
        let file = files.get(index).unwrap_or_else(|| panic!("no files[{index}]\n{}", self.describe()));
        self.field_str(file, "new_hash")
    }

    pub fn batch_id(&self) -> String {
        self.field_str(&self.answer(), "batch_id")
    }

    pub fn tokens_saved(&self) -> i64 {
        self.answer()
            .get("tokens_saved")
            .and_then(Json::as_i64)
            .unwrap_or_else(|| panic!("no integer tokens_saved\n{}", self.describe()))
    }

    pub fn output(&self) -> String {
        format!("{}\n{}", self.stdout, self.stderr)
    }

    fn field_str(&self, obj: &Json, key: &str) -> String {
        obj.get(key)
            .and_then(Json::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| panic!("no string {key}\n{}", self.describe()))
    }
}
