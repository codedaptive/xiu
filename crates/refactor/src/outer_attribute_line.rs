use crate::after_outer_attributes;
use crate::attribute_close::attribute_close;
use crate::attribute_line::AttributeLine;

pub(crate) fn outer_attribute_line(code: &str) -> AttributeLine {
    let rest = after_outer_attributes(code);
    if code.starts_with("#[") && rest.is_empty() {
        return AttributeLine::Whole;
    }
    if rest.starts_with("#[") || attribute_close(code, 1) == Ok(code.len()) {
        return AttributeLine::Parted;
    }
    AttributeLine::Other
}
