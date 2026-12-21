use std::io;
use std::time::Duration;

const STEP: Duration = Duration::from_millis(100);
const BUDGET: Duration = Duration::from_secs(5);

pub(crate) fn retry_in_use(
    mut remove: impl FnMut() -> io::Result<()>,
    in_use: impl Fn(&io::Error) -> bool,
    mut wait: impl FnMut(Duration),
) -> io::Result<()> {
    let mut waited = Duration::ZERO;
    loop {
        match remove() {
            Err(error) if waited < BUDGET && in_use(&error) => {
                wait(STEP);
                waited += STEP;
            }
            result => return result,
        }
    }
}
