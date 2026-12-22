// codechi:test zut
use std::collections::BTreeSet;

use super::seen_files;

#[test]
fn seen_files_gathers_the_sessions_files() {
    let log = concat!(
        r#"{"session":"s1","files":["/r/a.rs","/r/b.rs"]}"#,
        "\n",
        r#"{"session":"s2","files":["/r/c.rs"]}"#,
        "\n",
        "not json\n",
        r#"{"session":"s1"}"#,
        "\n",
        r#"{"files":["/r/d.rs"]}"#,
        "\n",
        r#"{"session":"s1","files":["/r/b.rs","/r/e.rs"]}"#,
        "\n",
    );
    let rows: [(&str, &[&str]); 3] =
        [("s1", &["/r/a.rs", "/r/b.rs", "/r/e.rs"]), ("s2", &["/r/c.rs"]), ("s3", &[])];
    for (session, want) in rows {
        let want: BTreeSet<String> = want.iter().map(|f| f.to_string()).collect();
        assert_eq!(seen_files(log, session), want, "{session}");
    }
}
