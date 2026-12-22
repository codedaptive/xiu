// codechi:test zut
use super::savings_log_line;

#[test]
fn savings_log_line_writes_one_json_object() {
    let rows: [(&str, &[&str], &str); 2] = [
        (
            "/r",
            &["/r/a.rs", "/r/b.rs"],
            r#"{"time":"2025-12-10T00:00:00Z","folder":"/r","verb":"rename","output_tokens":25,"baseline_tokens":100,"session":"lead-7","files":["/r/a.rs","/r/b.rs"]}"#,
        ),
        (
            "C:\\r \"x\"",
            &[],
            r#"{"time":"2025-12-10T00:00:00Z","folder":"C:\\r \"x\"","verb":"rename","output_tokens":25,"baseline_tokens":100,"session":"lead-7","files":[]}"#,
        ),
    ];
    for (folder, files, want) in rows {
        let files: Vec<String> = files.iter().map(|f| f.to_string()).collect();
        let line = savings_log_line("2025-12-10T00:00:00Z", folder, "rename", 25, 100, "lead-7", &files);
        assert_eq!(line, want, "{folder}");
    }
}
