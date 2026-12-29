#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TsPolicy {
    Alias,
    ReExport,
    TypeImport,
}
