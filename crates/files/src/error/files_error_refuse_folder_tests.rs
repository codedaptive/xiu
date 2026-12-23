// codechi:test zut
use super::FilesError;
use std::path::Path;

#[test]
fn files_error_refuse_folder() {
    for (name, found, expected) in [
        ("folder", Some(true), Err("src: is a folder")),
        ("file", Some(false), Ok(())),
        ("nothing", None, Ok(())),
    ] {
        let result = FilesError::refuse_folder(Path::new("src"), found);
        if let Err(error) = &result {
            assert!(matches!(error, FilesError::Refused { path, reason, why: crate::RefusedWhy::Other }
                if path == Path::new("src") && reason == "is a folder"), "{name}");
        }
        assert_eq!(result.map_err(|error| error.to_string()), expected.map_err(String::from), "{name}");
    }
}
