//! What one ccxiu run gave back, and its `--json` answer's fields.

use super::json::Json;
use super::parse::parse;

/// `code` is -1 when the process was ended by a signal.
pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Run {
    pub fn describe(&self) -> String {
        format!("exit {}\nstdout: {}\nstderr: {}", self.code, self.stdout, self.stderr)
    }

    pub fn answer(&self) -> Json {
        parse(self.stdout.trim()).unwrap_or_else(|e| panic!("stdout is not one JSON object ({e})\n{}", self.describe()))
    }

    pub fn outcome(&self) -> String {
        self.field_str(&self.answer(), "outcome")
    }

    pub fn files(&self) -> Vec<Json> {
        self.answer().get("files").and_then(Json::as_array).map(<[Json]>::to_vec).unwrap_or_default()
    }

    pub fn new_hash(&self, index: usize) -> String {
        let files = self.files();
        let file = files.get(index).unwrap_or_else(|| panic!("no files[{index}]\n{}", self.describe()));
        self.field_str(file, "new_hash")
    }

    pub fn batch_id(&self) -> String {
        self.field_str(&self.answer(), "batch_id")
    }

    fn field_str(&self, obj: &Json, key: &str) -> String {
        obj.get(key)
            .and_then(Json::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| panic!("no string {key}\n{}", self.describe()))
    }
}
