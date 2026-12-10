//! ccxiu: the Code Chi Xiu binary.
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let words: Vec<String> =
        std::env::args_os().skip(1).map(|word| word.to_string_lossy().into_owned()).collect();
    // With no readable working folder the repository resolves to an empty path, which the run reports as not a
    // folder.
    let cwd = std::env::current_dir().unwrap_or_default();
    let now_secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let code = cli::run_main(
        &words,
        &|key| std::env::var(key).ok(),
        &cwd,
        &mut std::io::stdin().lock(),
        &mut std::io::stdout().lock(),
        &mut std::io::stderr().lock(),
        now_secs,
    );
    std::process::exit(code);
}
