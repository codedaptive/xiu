use super::Scratch;

impl Scratch {
    pub(super) fn teardown(&self) -> Result<Vec<String>, String> {
        super::contained::contained(&self.base, &self.home, "xiu-accept-")?;
        Ok(super::teardown_problems::teardown_problems(&self.home))
    }
}
