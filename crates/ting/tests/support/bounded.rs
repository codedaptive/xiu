use super::{bounded_within, CALL_BOUND};

pub fn bounded<T: Send + 'static>(call: &str, run: impl FnOnce() -> T + Send + 'static) -> T {
    bounded_within(CALL_BOUND, call, run)
}
