// codechi:test zut
use super::read_savings_config;
use files::{Disk, MemoryDisk};
use std::path::Path;

#[test]
fn read_savings_config_handles_missing_valid_and_invalid_files() {
    let path = Path::new("/home/.config/ccxiu/config.toml");
    for (case, contents, expected, warnings, want_text) in [
        ("missing", None, None, 0, None),
        ("enabled", Some(&b"savings_line = true"[..]), Some(true), 0, None),
        ("unparseable", Some(&b"not a setting"[..]), None, 1, None),
        (
            "non-UTF-8",
            Some(&b"\xff"[..]),
            None,
            1,
            Some("ccxiu: ignoring ~/.config/ccxiu/config.toml: stream did not contain valid UTF-8"),
        ),
    ] {
        let disk = MemoryDisk::new();
        disk.create_dir_all(path.parent().unwrap()).unwrap();
        if let Some(bytes) = contents {
            disk.write_new(path, bytes).unwrap();
        }
        let mut texts = Vec::new();
        let config = read_savings_config(&disk, path, &mut |text| texts.push(text));
        assert_eq!((config.savings_line, config.moot, texts.len()), (expected, None, warnings), "{case}");
        if let Some(want) = want_text {
            assert_eq!(texts, [want], "{case}");
        }
    }
}
