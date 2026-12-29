// codechi:test zut
use super::read_ts_config;
use files::{Disk, MemoryDisk};
use std::path::Path;

type Expected = Result<[Option<&'static str>; 3], &'static str>;

const REFUSED: Expected = Err("not a strict JSON object");

#[test]
fn read_ts_config_rows() {
    let rows: [(&str, Expected); 14] = [
        (
            r#"{"extends":"../base.json","compilerOptions":{"moduleResolution":"Node16","module":"esnext","strict":true}}"#,
            Ok([Some("../base.json"), Some("Node16"), Some("esnext")]),
        ),
        (r#"{"files":[]}"#, Ok([None, None, None])),
        ("{\n// mode\n}", REFUSED),
        (r#"{/* mode */}"#, REFUSED),
        (r#"{"compilerOptions":{},}"#, REFUSED),
        (r#"{"files":["a",]}"#, REFUSED),
        ("{ invalid }", REFUSED),
        ("[]", REFUSED),
        ("{} {}", REFUSED),
        ("", REFUSED),
        (r#"{"extends":["./base.json"]}"#, Err("extends is not a string")),
        (r#"{"compilerOptions":1}"#, Err("compilerOptions is not an object")),
        (r#"{"compilerOptions":{"moduleResolution":null}}"#, Err("moduleResolution is not a string")),
        (r#"{"compilerOptions":{"module":1}}"#, Err("module is not a string")),
    ];
    let mut wrong = Vec::new();
    for (text, expected) in rows {
        let disk = MemoryDisk::new();
        disk.create_dir(Path::new("/repo")).unwrap();
        disk.write_new(Path::new("/repo/tsconfig.json"), text.as_bytes()).unwrap();
        let found = read_ts_config(&disk, Path::new("/repo"), None, "tsconfig.json");
        let right = match (&found, expected) {
            (Ok(Some((extends, resolution, module))), Ok(expected)) => {
                [extends.as_deref(), resolution.as_deref(), module.as_deref()] == expected
            }
            (Err(reason), Err(expected)) => reason.starts_with(expected),
            _ => false,
        };
        if !right {
            wrong.push(format!("{text:?}: {found:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
