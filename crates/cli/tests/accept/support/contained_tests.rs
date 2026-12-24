use super::contained::contained;
use super::temp_path::temp_path;
use super::Scratch;
use std::fs;

#[test]
fn contained_accepts_a_fresh_scratch() {
    let scratch = Scratch::new("contained");
    let result = contained(&scratch.base, &scratch.home, "xiu-accept-");
    assert!(result.is_ok(), "fresh scratch should be accepted: {result:?}");
    assert!(scratch.base.is_dir() && scratch.home.is_dir(), "fresh scratch must remain");
}

#[test]
fn contained_refuses_invalid_folders_without_removing_them() {
    let mut failures = Vec::new();
    for name in [
        "wrong prefix",
        "nested base",
        "nested home",
        #[cfg(unix)]
        "link base",
        #[cfg(unix)]
        "link home",
    ] {
        let owned = temp_path("contained-fixture-");
        let direct = temp_path("xiu-accept-contained-");
        fs::create_dir(&owned).unwrap();
        fs::write(owned.join("sentinel"), b"keep").unwrap();
        let base = match name {
            "wrong prefix" => owned.clone(),
            "nested base" => {
                let base = owned.join("xiu-accept-nested");
                fs::create_dir(&base).unwrap();
                base
            }
            #[cfg(unix)]
            "link base" => {
                std::os::unix::fs::symlink(&owned, &direct).unwrap();
                direct.clone()
            }
            _ => {
                fs::create_dir(&direct).unwrap();
                direct.clone()
            }
        };
        let home = match name {
            "nested home" => base.join("x").join("home"),
            _ => base.join("home"),
        };
        #[cfg(unix)]
        if name == "link home" {
            std::os::unix::fs::symlink(&owned, &home).unwrap();
        } else {
            fs::create_dir_all(&home).unwrap();
        }
        #[cfg(not(unix))]
        fs::create_dir_all(&home).unwrap();

        let result = contained(&base, &home, "xiu-accept-");
        let kept = fs::symlink_metadata(&base).is_ok()
            && fs::symlink_metadata(&home).is_ok()
            && owned.is_dir()
            && fs::read(owned.join("sentinel")).ok().as_deref() == Some(b"keep");
        if result.is_ok() || !kept {
            failures.push(format!("{name}: result={result:?}, everything kept={kept}"));
        }
        #[cfg(unix)]
        if name == "link base" {
            fs::remove_file(&direct).unwrap();
        }
        #[cfg(unix)]
        if name == "link home" {
            fs::remove_file(&home).unwrap();
        }
        if direct.is_dir() {
            fs::remove_dir_all(&direct).unwrap();
        }
        fs::remove_dir_all(&owned).unwrap();
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
