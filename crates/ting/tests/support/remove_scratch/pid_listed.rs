pub fn pid_listed(stdout: &str, pid: u32) -> bool {
    let pid = pid.to_string();
    stdout
        .lines()
        .filter_map(|line| line.trim().strip_prefix('"')?.split("\",\"").nth(1))
        .any(|field| field == pid)
}
