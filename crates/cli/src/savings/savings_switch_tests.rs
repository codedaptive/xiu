use super::savings_switch;

#[test]
fn savings_switch_reads_the_config_text() {
    let rows: [(&str, Result<bool, &str>); 13] = [
        ("", Ok(true)),
        ("# only a comment\n\n", Ok(true)),
        ("savings_line = false\n", Ok(false)),
        ("savings_line=true", Ok(true)),
        ("  savings_line   =   false   # quiet, please\n", Ok(false)),
        ("# off\nsavings_line = false\n", Ok(false)),
        ("savings_line = true\nsavings_line = false\n", Ok(false)),
        ("colour = true\n", Err("unknown key `colour`")),
        ("# head\nsavings_line\n", Err("line 2 does not parse")),
        ("[section]\n", Err("line 1 does not parse")),
        ("= true\n", Err("line 1 does not parse")),
        ("savings_line = yes\n", Err("savings_line must be true or false")),
        ("savings_line = \"false\"\n", Err("savings_line must be true or false")),
    ];
    for (text, want) in rows {
        assert_eq!(savings_switch(text), want.map_err(str::to_string), "{text:?}");
    }
}
