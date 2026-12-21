use crate::disk::Disk;
use std::path::Path;

pub(super) type Row = (&'static str, bool, fn(&dyn Disk, &Path));
