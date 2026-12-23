use super::{plan_recovery_on, RecoveryReport};
use crate::disk::RealDisk;
use std::path::Path;

pub fn plan_recovery_within(root: &Path, walls: Option<&str>) -> RecoveryReport {
    plan_recovery_on(&RealDisk, root, walls)
}
