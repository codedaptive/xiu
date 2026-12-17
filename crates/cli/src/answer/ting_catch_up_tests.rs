// codechi:test zut
use super::ting_catch_up;

#[test]
fn ting_catch_up_names_every_path_in_order() {
    let rows: [(&[&str], &str); 2] = [
        (&["a.txt"], "run ccting changed a.txt once Code Chi Ting answers, or let its watcher catch up"),
        (
            &["one.txt", "sub/two.txt"],
            "run ccting changed one.txt sub/two.txt once Code Chi Ting answers, or let its watcher catch up",
        ),
    ];
    for (paths, expected) in rows {
        let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        assert_eq!(ting_catch_up(&paths), expected, "{paths:?}");
    }
}
