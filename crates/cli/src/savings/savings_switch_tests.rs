// codechi:test zit
use super::{savings_switch, SavingsConfig};

type Want = Result<Option<bool>, &'static str>;

#[test]
fn savings_switch_reads_the_config_text() {
    let rows: [(&str, Want); 16] = [
        ("", Ok(None)),
        ("# only a comment\n\n", Ok(None)),
        ("savings_line = false\n", Ok(Some(false))),
        ("savings_line=true", Ok(Some(true))),
        ("  savings_line   =   false   # quiet, please\n", Ok(Some(false))),
        ("# off\nsavings_line = false\n", Ok(Some(false))),
        ("savings_line = true\nsavings_line = false\n", Ok(Some(false))),
        ("moot = yes", Err("moot must be true or false")),
        ("colour = true\n", Err("unknown key `colour`")),
        ("state = false\n", Err("unknown key `state`")),
        ("savings_line = true\ncolour = true\n", Err("unknown key `colour`")),
        ("# head\nsavings_line\n", Err("line 2 does not parse")),
        ("[section]\n", Err("line 1 does not parse")),
        ("= true\n", Err("line 1 does not parse")),
        ("savings_line = yes\n", Err("savings_line must be true or false")),
        ("savings_line = \"false\"\n", Err("savings_line must be true or false")),
    ];
    for (text, want) in rows {
        let want = want.map(|savings_line| SavingsConfig { savings_line, moot: None }).map_err(str::to_string);
        assert_eq!(savings_switch(text), want, "{text:?}");
    }
    for (text, savings_line, moot) in [
        ("moot = true", None, Some(true)),
        ("savings_line=true\nmoot=false # off", Some(true), Some(false)),
    ] {
        assert_eq!(savings_switch(text), Ok(SavingsConfig { savings_line, moot }), "{text:?}");
    }
}
