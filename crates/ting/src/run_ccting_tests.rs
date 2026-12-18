// codechi:test zut
use super::stand_in_host::StandInHost;
use crate::run_ccting::run_ccting;
use crate::spawn_output::SpawnOutput;
use crate::spawner::Spawner;
use crate::TingError;
use std::cell::RefCell;
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

type Call = (PathBuf, Vec<OsString>, Option<Vec<u8>>);

struct StandInSpawner {
    calls: RefCell<Vec<Call>>,
    output: Result<(i32, &'static str), TingError>,
}

impl Spawner for StandInSpawner {
    fn run(&self, program: &Path, args: &[OsString], stdin: Option<&[u8]>) -> Result<SpawnOutput, TingError> {
        self.calls.borrow_mut().push((program.into(), args.to_vec(), stdin.map(<[u8]>::to_vec)));
        let (code, text) = self.output.clone()?;
        Ok(SpawnOutput { code: Some(code), stdout: text.into(), stderr: b"bad".to_vec() })
    }
}

#[test]
fn run_ccting_rows() {
    #[cfg(windows)]
    let program = "bin/ccting.exe";
    #[cfg(not(windows))]
    let program = "bin/ccting";
    let good = r#"{"indexState":[{"folder":"/root"}]}"#;
    let other = r#"{"indexState":[{"folder":"/other"}]}"#;
    let root = Ok("/root");
    let missing = Err(TingError::NotAvailable);
    let rows = [
        ("canonicalize", Err(ErrorKind::NotFound), true, true, Ok((0, good)), missing.clone()),
        ("file", root, false, true, Ok((0, good)), missing.clone()),
        ("not on path", root, true, false, Ok((0, good)), missing),
        ("spawn", root, true, true, Err(TingError::Unreadable { detail: "pipe".into() }),
            Err(TingError::Unreadable { detail: "pipe".into() })),
        ("exit", root, true, true, Ok((2, good)), Err(TingError::Failed { code: Some(2), stderr: "bad".into() })),
        ("index", root, true, true, Ok((0, other)), Err(TingError::OutsideRepo { index: "/other".into() })),
        ("good", root, true, true, Ok((0, good)), Ok(good.to_string())),
        ("arguments", root, true, true, Ok((0, "{}")), Ok("{}".to_string())),
    ];
    for (case, canonical, directory, found, output, expected) in rows {
        let host = StandInHost {
            vars: [("PATH", "bin".into())].into(),
            files: found.then(|| PathBuf::from(program)).into_iter().collect(),
            root: canonical.map(PathBuf::from),
            directory,
        };
        let spawner = StandInSpawner { calls: RefCell::default(), output };
        let result = run_ccting(&host, &spawner, Path::new("repo"), "parse-check", &["a.rs"], Some(b"fn f() {}"));
        assert_eq!(result, expected, "{case}");
        if case == "arguments" {
            let args = ["parse-check", "--path", "repo", "--json", "a.rs"].map(OsString::from);
            assert_eq!(spawner.calls.into_inner(), [(program.into(), args.into(), Some(b"fn f() {}".to_vec()))]);
        }
    }
}
