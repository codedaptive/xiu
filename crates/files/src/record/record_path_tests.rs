// codechi:test zut

use super::record_path;
use crate::FilesError;
use crate::RefusedWhy;
use std::path::{Path, PathBuf};

#[test]
fn record_path_cases() {
    let good = "0123456789abcdef".repeat(4);
    let cases = [
        ("well formed", good.clone(), Ok(format!("/r/.xiu/batches/{good}.json"))),
        ("uppercase", good.to_uppercase(), Err(format!("/r/.xiu/batches/{}.json", good.to_uppercase()))),
        ("too short", good[..63].to_string(), Err(format!("/r/.xiu/batches/{}.json", &good[..63]))),
        ("too long", format!("{good}0"), Err(format!("/r/.xiu/batches/{good}0.json"))),
        ("non-hex", "g".repeat(64), Err(format!("/r/.xiu/batches/{}.json", "g".repeat(64)))),
        ("path trick", "../x".to_string(), Err("/r/.xiu/batches/../x.json".to_string())),
        ("empty", String::new(), Err("/r/.xiu/batches/.json".to_string())),
    ];
    for (name, id, expected) in cases {
        let outcome = match record_path(Path::new("/r"), &id) {
            Ok(path) => Ok(path),
            Err(FilesError::Refused { path, reason, why: RefusedWhy::Record }) if reason == "no batch record" => Err(path),
            Err(other) => panic!("{name}: {other:?}"),
        };
        assert_eq!(outcome, expected.map(PathBuf::from).map_err(PathBuf::from), "{name}");
    }
}
