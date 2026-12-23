// codechi:test zut
use super::inline_writes;
use edits::LinesChanged;
use files::Eol;
use refactor::{DefinitionLines, InlineFile, InlineRewrite};

#[test]
fn inline_writes_excludes_unchanged_files_and_includes_deletions_in_range() {
    for (lines, deleted, range) in [
        (vec![2, 6], None, (2, 6)),
        (vec![], Some((3, 4)), (3, 4)),
        (vec![6], Some((1, 2)), (1, 6)),
        (vec![2], Some((4, 5)), (2, 5)),
    ] {
        let inputs = vec![
            InlineFile { path: "a.py".into(), content: b"f()".to_vec(), calls: vec![] },
            InlineFile { path: "b.py".into(), content: "é\r\nf()\r\nx\r\ny\r\nz\r\nf()".into(), calls: vec![] },
        ];
        let plan = vec![
            InlineRewrite {
                path: "a.py".into(), content: b"f()".to_vec(), lines_changed: vec![],
                unverified: vec![], deleted_lines: None,
            },
            InlineRewrite {
                path: "b.py".into(), content: b"new".to_vec(), lines_changed: lines, unverified: vec![],
                deleted_lines: deleted.map(|(start_line, end_line)| DefinitionLines { start_line, end_line }),
            },
        ];
        let writes = inline_writes(inputs, vec!["first".into(), "second".into()], plan);
        assert_eq!(writes, vec![(
            "b.py".into(), Some("second".into()), 20, b"new".to_vec(), LinesChanged(Some(range)), Eol::Crlf,
        )]);
    }
}
