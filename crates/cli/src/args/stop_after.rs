pub fn stop_after(value: Option<&str>) -> Option<usize> {
    value?.parse().ok().filter(|count| *count > 0)
}
