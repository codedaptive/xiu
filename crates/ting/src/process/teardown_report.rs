pub struct TeardownReport {
    pub stop: Option<Result<std::process::Output, String>>,
    pub remaining: Vec<&'static str>,
    pub removed: Result<(), String>,
}
