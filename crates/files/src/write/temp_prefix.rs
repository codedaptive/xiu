use std::ffi::{OsStr, OsString};

pub(crate) fn temp_prefix(name: &OsStr) -> OsString {
    let mut prefix = OsString::from(".");
    prefix.push(name);
    prefix.push(".xiu-tmp-");
    prefix
}
