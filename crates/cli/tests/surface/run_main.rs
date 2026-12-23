// codechi:test zit
use cli::{run_main, Host};
use files::Disk;
use serde_json::Value;
use std::cell::Cell;
use std::path::Path;

use super::support::NoMoot;

#[test]
fn serve_reads_the_clock_for_each_stats_call() {
    let words = ["--repo", "/repo", "serve", "--mcp"].map(String::from);
    let mut input = &br#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"xiu_stats"}}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"xiu_stats"}}
"#[..];
    let now = Cell::new(1_768_003_200);
    let mut stdout = Vec::new();
    let disk = files::MemoryDisk::new();
    disk.create_dir_all(Path::new("/repo")).unwrap();
    let host = Host { disk: &disk, env: &|_| None, now_secs: &|| now.replace(1_768_867_200), moot: &NoMoot, stop: None };
    let code = run_main(&words, &host, &ting::FakeTing::default(), Path::new("/"), &mut input, &mut stdout, &mut Vec::new());
    assert_eq!(code, 0);
    let mut replies = std::str::from_utf8(&stdout).unwrap().lines();
    for (id, since) in [(1, "2026-01-03T00:00:00Z"), (2, "2026-01-13T00:00:00Z")] {
        let reply: Value = serde_json::from_str(replies.next().unwrap()).unwrap();
        assert_eq!(reply["id"], id);
        assert_eq!(reply["result"]["structuredContent"]["since"], since, "call {id}");
    }
}
