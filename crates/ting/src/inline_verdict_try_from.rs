// Reads an InlineVerdict from the verdict keys Ting writes.
use crate::inline_verdict::InlineVerdict;
use crate::raw_verdict::RawVerdict;

/// `inlinable` true needs a body (missing params are empty); false needs a reason. A missing one is the error text.
impl TryFrom<RawVerdict> for InlineVerdict {
    type Error = String;

    fn try_from(raw: RawVerdict) -> Result<Self, Self::Error> {
        if raw.inlinable {
            let body = raw.body.ok_or("inlinable is true but body is missing")?;
            return Ok(Self::Inlinable { body, params: raw.params.unwrap_or_default() });
        }
        let reason = raw.reason.ok_or("inlinable is false but reason is missing")?;
        Ok(Self::Refused { reason })
    }
}
