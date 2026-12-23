#[derive(Clone, Copy, Debug)]
pub(super) enum Answer {
    Ok,
    RefusedPrefix(&'static str),
    RefusedExact(&'static str),
    #[cfg(unix)]
    LeadsOut(&'static str),
    Exists(&'static str),
    Missing,
}
