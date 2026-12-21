use std::cell::RefCell;
use std::io::{BufRead, Write};
use std::path::Path;

use serde_json::Value;

use super::{answer_call, render_answer, run_stats, settle_savings};
use crate::answer::answer_json;
use crate::args::{read_command_line, read_verb_args, resolve_settings, CommandLine, Settings, UsageError, Verb, VerbCall};
use crate::exit::exit_code_for;
use edits::LiveTing;
use crate::help::{describe_line, help_text, version_line};
use crate::mcp::serve_mcp;
use crate::moot::{moot_after_call, ProcessMootRunner};
use crate::savings::read_savings_stats;

pub fn run_main(
    words: &[String],
    env: &dyn Fn(&str) -> Option<String>,
    cwd: &Path,
    stdin: &mut dyn BufRead,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
    now_secs: &dyn Fn() -> u64,
) -> i32 {
    let line = match read_command_line(words) {
        Ok(line) => line,
        Err(error) => return usage(stderr, &error.message),
    };
    let flags = &line.flags;
    let text = if flags.help {
        help_text()
    } else if flags.describe {
        describe_line() + "\n"
    } else if flags.version {
        version_line() + "\n"
    } else {
        return run_command(&line, env, cwd, stdin, stdout, stderr, now_secs);
    };
    let _ = stdout.write_all(text.as_bytes());
    0
}

fn run_command(
    line: &CommandLine,
    env: &dyn Fn(&str) -> Option<String>,
    cwd: &Path,
    stdin: &mut dyn BufRead,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
    now_secs: &dyn Fn() -> u64,
) -> i32 {
    let Some(word) = line.verb.as_deref() else {
        return usage(stderr, "no command given");
    };
    let settings = match resolve_settings(&line.flags, env, cwd) {
        Ok(settings) => settings,
        Err(error) => return usage(stderr, &error.message),
    };
    if word == "stats" {
        let text = match run_stats(&line.rest, settings.json, env, now_secs()) {
            Ok(text) => text,
            Err(error) => return usage(stderr, &error.message),
        };
        let _ = stdout.write_all(text.as_bytes());
        return 0;
    }
    if !settings.repo.is_dir() {
        return usage(stderr, &format!("the repository `{}` is not a folder", settings.repo.display()));
    }
    if word == "serve" {
        if line.rest != ["--mcp"] {
            return usage(stderr, "`serve` takes `--mcp` and nothing else");
        }
        return serve(&settings, env, stdin, stdout, stderr, now_secs);
    }
    let Some(verb) = Verb::from_cli_name(word) else {
        return usage(stderr, &format!("unknown command `{word}`"));
    };
    let now_secs = now_secs();
    let mut answer = match read_verb_args(verb, &line.rest)
        .and_then(|call| answer_call(&call, &settings.repo, settings.walls.as_deref(), &LiveTing, &LiveTing, &LiveTing))
    {
        Ok(answer) => answer,
        Err(error) => return usage(stderr, &error.message),
    };
    let mut warn = warner(settings.quiet, stderr);
    let savings = settle_savings(&mut answer, settings.json, &settings.repo, env, now_secs, &mut warn);
    let text = render_answer(&answer, settings.json, savings.as_deref());
    let _ = stdout.write_all(text.as_bytes());
    let code = exit_code_for(answer.outcome).number();
    moot_after_call(&answer, code, &settings.repo, env, now_secs, &mut ProcessMootRunner);
    code
}

fn serve(
    settings: &Settings,
    env: &dyn Fn(&str) -> Option<String>,
    stdin: &mut dyn BufRead,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
    now_secs: &dyn Fn() -> u64,
) -> i32 {
    let mut warn = warner(settings.quiet, stderr);
    let pending = RefCell::new(None);
    let mut run = |call: VerbCall| -> Result<Value, UsageError> {
        let now_secs = now_secs();
        if call.verb == Verb::Stats {
            let since = call.args.get("since").and_then(Value::as_str);
            return read_savings_stats(env, now_secs, since).map_err(|message| UsageError { message });
        }
        let mut answer = answer_call(&call, &settings.repo, settings.walls.as_deref(), &LiveTing, &LiveTing, &LiveTing)?;
        settle_savings(&mut answer, true, &settings.repo, env, now_secs, &mut warn);
        pending.replace(Some((answer.clone(), exit_code_for(answer.outcome).number(), now_secs)));
        Ok(answer_json(&answer))
    };
    let mut after = || {
        if let Some((answer, code, now_secs)) = pending.take() {
            moot_after_call(&answer, code, &settings.repo, env, now_secs, &mut ProcessMootRunner);
        }
    };
    match serve_mcp(stdin, stdout, &mut run, &mut after) {
        Ok(()) => 0,
        Err(_) => 5,
    }
}

fn warner(quiet: bool, stderr: &mut dyn Write) -> impl FnMut(String) + '_ {
    move |message| {
        if !quiet {
            let _ = writeln!(stderr, "{message}");
        }
    }
}

fn usage(stderr: &mut dyn Write, message: &str) -> i32 {
    let _ = write!(stderr, "ccxiu: {message}\nnext: ccxiu --help\n");
    2
}
