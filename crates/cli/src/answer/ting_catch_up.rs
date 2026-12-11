/// The next step that tells the caller how to catch Ting up on `paths`.
pub fn ting_catch_up(paths: &[String]) -> String {
    format!("run ccting changed {} once Code Chi Ting answers, or let its watcher catch up", paths.join(" "))
}
