use super::ImportRefusal;
use super::go_package_line::go_package_line;

#[test]
fn go_package_line_rows() {
    let missing = ImportRefusal::UnsafeMove { form: "a Go file with no package clause" };
    let rows = [
        ("first line", "package a\nfunc f() {}", Ok(1)),
        ("past a build tag and a comment naming package", "//go:build x\n\n/*\npackage no\n*/\npackage a", Ok(6)),
        ("no clause", "func f() {}", Err(missing.clone())),
        ("only a commented clause", "// package a", Err(missing.clone())),
        ("empty file", "", Err(missing.clone())),
        ("unclosed comment", "/*\npackage a", Err(missing)),
    ];
    for (row, file, expected) in rows {
        assert_eq!(go_package_line(&file.lines().collect::<Vec<_>>()), expected, "{row}");
    }
}
