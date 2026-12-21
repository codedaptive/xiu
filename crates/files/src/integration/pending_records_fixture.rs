use super::scratch_dir::ScratchDir;
use std::fs;

pub(super) const FIRST_ID: &str = "0000000000000000000000000000000000000000000000000000000000000001";
const SECOND_ID: &str = "0000000000000000000000000000000000000000000000000000000000000002";
pub(super) const FIRST_RECORD: &str = ".xiu/batches/0000000000000000000000000000000000000000000000000000000000000001.json";
pub(super) const SECOND_RECORD: &str = ".xiu/batches/0000000000000000000000000000000000000000000000000000000000000002.json";

pub(super) fn pending_records_fixture() -> ScratchDir {
    let dir = ScratchDir::new();
    fs::create_dir_all(dir.path().join(".xiu/batches")).unwrap();
    for (id, record, path, content) in [
        (FIRST_ID, FIRST_RECORD, "first.txt", "new\n"),
        (SECOND_ID, SECOND_RECORD, "second.txt", "other\n"),
    ] {
        fs::write(dir.path().join(path), content).unwrap();
        let json = serde_json::json!({
            "batch_id": id, "state": "pending", "files": [{
                "op": "write", "path": path, "destination": null, "old_content": "6f6c640a",
                "old_hash": "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee",
                "new_hash": "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"
            }]
        });
        fs::write(dir.path().join(record), serde_json::to_vec(&json).unwrap()).unwrap();
    }
    dir
}
