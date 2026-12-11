//! Starts one ccxiu command line for a scratch repository.

use super::call::Call;
use super::scratch::Scratch;

/// A call of `verb` in `scratch`'s repository; add arguments with `Call`'s methods, then `run` it.
pub fn ccxiu<'a>(scratch: &'a Scratch, verb: &str) -> Call<'a> {
    Call { scratch, verb: verb.to_string(), flags: Vec::new(), args: Vec::new(), env: Vec::new(), json: true }
}
