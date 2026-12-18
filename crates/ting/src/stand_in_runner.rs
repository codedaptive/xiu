use crate::ccting_runner::CctingRunner;
use crate::TingError;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

type Call = (PathBuf, String, Vec<String>, Option<Vec<u8>>);

pub(crate) struct StandInRunner {
    pub(crate) answer: Result<String, TingError>,
    pub(crate) calls: RefCell<Vec<Call>>,
}

impl CctingRunner for StandInRunner {
    fn run(&self, repo: &Path, command: &str, operands: &[&str], stdin: Option<&[u8]>) -> Result<String, TingError> {
        self.calls.borrow_mut().push((
            repo.into(),
            command.into(),
            operands.iter().map(|s| s.to_string()).collect(),
            stdin.map(<[u8]>::to_vec),
        ));
        self.answer.clone()
    }
}
