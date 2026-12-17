use std::env;

fn main() {
    std::fs::write(
        env::current_exe().unwrap().parent().unwrap().join("stop-reached"),
        format!(
            "{}\n{}\n",
            env::var("CCTING_STATE_DIR").unwrap_or_default(),
            env::args().skip(1).collect::<Vec<_>>().join(" ")
        ),
    )
    .unwrap();
}
