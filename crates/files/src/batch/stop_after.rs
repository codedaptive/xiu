//! stop_after: the item count after which a test run stops, from the value of `XIU_TEST_STOP_AFTER`.

/// A positive integer gives Some; unset, zero or anything unparsable gives None, so the switch has no effect.
pub(crate) fn stop_after(value: Option<&str>) -> Option<usize> {
    value?.parse().ok().filter(|count| *count > 0)
}
