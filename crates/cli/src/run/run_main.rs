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
use crate::savings::read_savings_stats;

/// Runs one ccxiu command line and returns its exit code.
///
/// `words` is the command line without the program name. The shared flags `--help`, `--describe` and `--version`
/// answer at once, and `stats` answers from the savings log without a repository; otherwise the command runs in the
/// repository the settings name, its answer goes to stdout and its warnings to stderr (none with `--quiet`). A
/// command line that cannot be read writes nothing to stdout, the problem and the next step to stderr, and returns 2.
pub fn run_main(
    words: &[String],
    env: &dyn Fn(&str) -> Option<String>,
    cwd: &Path,
    stdin: &mut dyn BufRead,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
    now_secs: u64,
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
    // A stdout that cannot be written to has no reader left to tell; the exit code still says the run was done.
    let _ = stdout.write_all(text.as_bytes());
    0
}

/// Runs the command word of a command line that asked for no help, description or version.
fn run_command(
    line: &CommandLine,
    env: &dyn Fn(&str) -> Option<String>,
    cwd: &Path,
    stdin: &mut dyn BufRead,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
    now_secs: u64,
) -> i32 {
    let Some(word) = line.verb.as_deref() else {
        return usage(stderr, "no command given");
    };
    let settings = match resolve_settings(&line.flags, env, cwd) {
        Ok(settings) => settings,
        Err(error) => return usage(stderr, &error.message),
    };
    if word == "stats" {
        let text = match run_stats(&line.rest, settings.json, env, now_secs) {
            Ok(text) => text,
            Err(error) => return usage(stderr, &error.message),
        };
        // As in `run_main`: the exit code carries the outcome even when stdout has gone.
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
    let mut answer = match read_verb_args(verb, &line.rest)
        .and_then(|call| answer_call(&call, &settings.repo, settings.walls.as_deref(), &LiveTing))
    {
        Ok(answer) => answer,
        Err(error) => return usage(stderr, &error.message),
    };
    let mut warn = warner(settings.quiet, stderr);
    let savings = settle_savings(&mut answer, settings.json, &settings.repo, env, now_secs, &mut warn);
    let text = render_answer(&answer, settings.json, savings.as_deref());
    // As in `run_main`: the exit code carries the outcome even when stdout has gone.
    let _ = stdout.write_all(text.as_bytes());
    exit_code_for(answer.outcome).number()
}

/// `ccxiu serve --mcp`: answers MCP messages from stdin until it ends; 5 when stdin or stdout fails. `xiu_stats`
/// answers with the same JSON as `ccxiu stats --json`; every other tool with the command's JSON Answer.
fn serve(
    settings: &Settings,
    env: &dyn Fn(&str) -> Option<String>,
    stdin: &mut dyn BufRead,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
    now_secs: u64,
) -> i32 {
    let mut warn = warner(settings.quiet, stderr);
    let mut run = |call: VerbCall| -> Result<Value, UsageError> {
        if call.verb == Verb::Stats {
            let since = call.args.get("since").and_then(Value::as_str);
            return read_savings_stats(env, now_secs, since).map_err(|message| UsageError { message });
        }
        let mut answer = answer_call(&call, &settings.repo, settings.walls.as_deref(), &LiveTing)?;
        settle_savings(&mut answer, true, &settings.repo, env, now_secs, &mut warn);
        Ok(answer_json(&answer))
    };
    match serve_mcp(stdin, stdout, &mut run) {
        Ok(()) => 0,
        Err(_) => 5,
    }
}

/// Writes each warning to stderr as one line, or drops it when the run is quiet.
fn warner(quiet: bool, stderr: &mut dyn Write) -> impl FnMut(String) + '_ {
    move |message| {
        if !quiet {
            // A warning that cannot be written changes nothing the run answers.
            let _ = writeln!(stderr, "{message}");
        }
    }
}

/// Reports an unreadable command line: the problem and the next step on stderr, exit 2.
fn usage(stderr: &mut dyn Write, message: &str) -> i32 {
    // Nothing more can be said when stderr itself has gone; the exit code still reports the usage error.
    let _ = write!(stderr, "ccxiu: {message}\nnext: ccxiu --help\n");
    2
}
