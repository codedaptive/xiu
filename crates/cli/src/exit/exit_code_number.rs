use super::ExitCode;

impl ExitCode {
    /// The process exit status for this code.
    pub fn number(self) -> i32 {
        match self {
            ExitCode::Done => 0,
            ExitCode::Refused => 1,
            ExitCode::Usage => 2,
            ExitCode::Unavailable => 3,
            ExitCode::Stale => 4,
            ExitCode::DiskFailed => 5,
        }
    }
}
