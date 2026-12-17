// codechi:test zit
use crate::read_output::read_output;
use crate::ting_error::TingError;

// Exit code, stdout, stderr, expected answer.
type Row = (Option<i32>, &'static [u8], &'static [u8], Result<String, TingError>);

#[test]
fn read_output_rows() {
    let rows: [Row; 4] = [
        (Some(0), b"{\"accepted\":[]}", b"", Ok("{\"accepted\":[]}".to_string())),
        (
            Some(0),
            b"\xff\xfe",
            b"",
            Err(TingError::Unreadable { detail: "invalid utf-8 sequence of 1 bytes from index 0".to_string() }),
        ),
        (Some(1), b"ignored", b"no index\n", Err(TingError::Failed { code: Some(1), stderr: "no index\n".to_string() })),
        (None, b"", b"bad \xff", Err(TingError::Failed { code: None, stderr: "bad \u{fffd}".to_string() })),
    ];
    for (code, stdout, stderr, expected) in rows {
        assert_eq!(read_output(code, stdout.to_vec(), stderr.to_vec()), expected, "code {code:?} stdout {stdout:?}");
    }
}
