// The one replaceable piece saying which flags ccting runs with. The spec names no probe for a part, so the probe is
// kept here alone: a part is read from the Commands table of `ccting --help`.

/// The arguments of a probe: `--version` for availability, `--help` for the listing a part is read from.
pub(crate) fn probe_args(for_part: bool) -> &'static [&'static str] {
    if for_part { &["--help"] } else { &["--version"] }
}
