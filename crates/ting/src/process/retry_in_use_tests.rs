// codechi:test zut
use super::retry_in_use::retry_in_use;
use std::io;
use std::time::Duration;

#[test]
fn retry_in_use_rows() {
    let busy = Err(32);
    for (name, results, calls, waited, expected) in [
        ("ok", vec![Ok(())], 1, Duration::ZERO, Ok(())),
        ("released", vec![busy, busy, Ok(())], 3, Duration::from_millis(200), Ok(())),
        ("other", vec![Err(2)], 1, Duration::ZERO, Err(2)),
        ("always busy", vec![busy; 51], 51, Duration::from_secs(5), Err(32)),
    ] {
        let mut queue = results.into_iter();
        let mut attempts = 0;
        let mut waits = Vec::new();
        let result = retry_in_use(
            || {
                attempts += 1;
                queue.next().expect(name).map_err(io::Error::from_raw_os_error)
            },
            |e| e.raw_os_error() == Some(32),
            |step| waits.push(step),
        );
        assert_eq!(attempts, calls, "{name}");
        assert_eq!(waits.iter().sum::<Duration>(), waited, "{name}");
        assert!(waits.iter().all(|&d| d == Duration::from_millis(100)), "{name}");
        assert_eq!(result.map_err(|e| e.raw_os_error().unwrap()), expected, "{name}");
    }
}
