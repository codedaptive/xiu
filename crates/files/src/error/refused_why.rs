#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusedWhy {
    OutsideRoot,
    OutsideWalls,
    Link,
    NotRegularFile,
    RecordPath,
    Record,
    OffUnix,
    Other,
}
