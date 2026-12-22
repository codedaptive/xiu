use crate::attribute_close::attribute_close;

pub fn after_outer_attributes(line: &str) -> &str {
    let mut s = line.trim_start();
    while let Some(rest) = s.strip_prefix("#[") {
        match attribute_close(rest, 1).ok() {
            Some(end) => s = rest[end..].trim_start(),
            None => return s,
        }
    }
    s
}
