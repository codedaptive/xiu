use std::time::{SystemTime, UNIX_EPOCH};

struct ExitAfter(usize);

impl files::StopHook for ExitAfter {
    fn after_item(&self, done: usize) {
        if done == self.0 {
            std::process::exit(9);
        }
    }
}

fn main() {
    let words: Vec<String> =
        std::env::args_os().skip(1).map(|word| word.to_string_lossy().into_owned()).collect();
    let cwd = std::env::current_dir().unwrap_or_default();
    let stop = cli::stop_after(std::env::var("XIU_TEST_STOP_AFTER").ok().as_deref()).map(ExitAfter);
    let host = cli::Host {
        env: &|key| std::env::var(key).ok(),
        now_secs: &|| SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs()),
        stop: stop.as_ref().map(|hook| hook as &dyn files::StopHook),
    };
    let code = cli::run_main(
        &words,
        &host,
        &cwd,
        &mut std::io::stdin().lock(),
        &mut std::io::stdout().lock(),
        &mut std::io::stderr().lock(),
    );
    std::process::exit(code);
}
