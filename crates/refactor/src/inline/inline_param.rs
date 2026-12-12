#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineParam {
    pub name: Option<String>,
    pub text: String,
}
