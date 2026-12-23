use super::{recover_on, RecoveryReport};
use crate::disk::RealDisk;
use std::path::Path;

pub fn recover_within(root: &Path, walls: Option<&str>) -> RecoveryReport {
    recover_on(&RealDisk, root, walls)
}
