use super::{savings_switch, SavingsConfig};

/// The switches a config text gives, as (savings_line, state), or the error.
type Want = Result<(bool, bool), &'static str>;

#[test]
fn savings_switch_reads_the_config_text() {
    let rows: [(&str, Want); 19] = [
        ("", Ok((true, true))),
        ("# only a comment\n\n", Ok((true, true))),
        ("savings_line = false\n", Ok((false, true))),
        ("savings_line=true", Ok((true, true))),
        ("  savings_line   =   false   # quiet, please\n", Ok((false, true))),
        ("# off\nsavings_line = false\n", Ok((false, true))),
        ("savings_line = true\nsavings_line = false\n", Ok((false, true))),
        ("state = false\n", Ok((true, false))),
        ("state=true", Ok((true, true))),
        ("savings_line = false\nstate = false\n", Ok((false, false))),
        ("state = false # keep nothing\nsavings_line = true\n", Ok((true, false))),
        ("colour = true\n", Err("unknown key `colour`")),
        ("state = false\ncolour = true\n", Err("unknown key `colour`")),
        ("# head\nsavings_line\n", Err("line 2 does not parse")),
        ("[section]\n", Err("line 1 does not parse")),
        ("= true\n", Err("line 1 does not parse")),
        ("savings_line = yes\n", Err("savings_line must be true or false")),
        ("savings_line = \"false\"\n", Err("savings_line must be true or false")),
        ("state = off\n", Err("state must be true or false")),
    ];
    for (text, want) in rows {
        let want = want
            .map(|(savings_line, state)| SavingsConfig { savings_line, state })
            .map_err(str::to_string);
        assert_eq!(savings_switch(text), want, "{text:?}");
    }
}
