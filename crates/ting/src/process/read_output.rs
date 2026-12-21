use crate::ting_error::TingError;

pub(crate) fn read_output(code: Option<i32>, stdout: Vec<u8>, stderr: Vec<u8>) -> Result<String, TingError> {
    if code != Some(0) {
        return Err(TingError::Failed { code, stderr: String::from_utf8_lossy(&stderr).into_owned() });
    }
    String::from_utf8(stdout).map_err(|error| TingError::Unreadable { detail: error.to_string() })
}
