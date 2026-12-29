// codechi:test zut
use super::{savings_switch, SavingsConfig};

type Want = Result<Option<bool>, &'static str>;

#[test]
fn savings_switch_reads_the_config_text() {
    let unset = SavingsConfig::default();
    let rows: [(&str, Want); 20] = [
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
        ("ts_allow_aliases = yes", Err("ts_allow_aliases must be true or false")),
        ("ts_allow_reexports = 0", Err("ts_allow_reexports must be true or false")),
        ("ts_allow_type_imports =", Err("ts_allow_type_imports must be true or false")),
        ("ts_allow_reexport = false", Err("unknown key `ts_allow_reexport`")),
    ];
    for (text, want) in rows {
        let want = want.map(|savings_line| SavingsConfig { savings_line, ..unset }).map_err(str::to_string);
        assert_eq!(savings_switch(text), want, "{text:?}");
    }
    for (text, want) in [
        ("moot = true", SavingsConfig { moot: Some(true), ..unset }),
        (
            "savings_line=true\nmoot=false # off",
            SavingsConfig { savings_line: Some(true), moot: Some(false), ..unset },
        ),
        ("ts_allow_aliases = false", SavingsConfig { ts_allow_aliases: Some(false), ..unset }),
        ("ts_allow_aliases = true", SavingsConfig { ts_allow_aliases: Some(true), ..unset }),
        ("ts_allow_reexports = false", SavingsConfig { ts_allow_reexports: Some(false), ..unset }),
        ("ts_allow_reexports = true", SavingsConfig { ts_allow_reexports: Some(true), ..unset }),
        ("ts_allow_type_imports = false", SavingsConfig { ts_allow_type_imports: Some(false), ..unset }),
        ("ts_allow_type_imports = true", SavingsConfig { ts_allow_type_imports: Some(true), ..unset }),
        (
            "savings_line = false\nts_allow_aliases = false\nmoot = true\nts_allow_reexports = true\nts_allow_type_imports = false",
            SavingsConfig {
                moot: Some(true),
                savings_line: Some(false),
                ts_allow_aliases: Some(false),
                ts_allow_reexports: Some(true),
                ts_allow_type_imports: Some(false),
            },
        ),
    ] {
        assert_eq!(savings_switch(text), Ok(want), "{text:?}");
    }
}
