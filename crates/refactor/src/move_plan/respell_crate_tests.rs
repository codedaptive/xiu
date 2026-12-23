// codechi:test zut
use super::respell_crate;

#[test]
fn respell_crate_rows() {
    for (name, text, expected) in [
        ("tab", "use\tcrate::a::x as y;", vec!["use\tlib::a::x as y;"]),
        ("group", "use{crate::a::x};", vec!["use{lib::a::x};"]),
        ("crate alias", "use crate as c;", vec!["use lib as c;"]),
        ("group alias", "use {crate as c, crate::b::y};", vec!["use {lib as c, lib::b::y};"]),
        ("block", "fn f() {use crate::a::x;}", vec!["fn f() {use lib::a::x;}"]),
        ("visibility", "pub(crate)use crate::a::x as y;", vec!["pub(crate)use lib::a::x as y;"]),
        ("spaces", "use crate :: a::x as y;", vec!["use lib :: a::x as y;"]),
        ("visibility and spaces", "pub(crate) use crate :: a::x;", vec!["pub(crate) use lib :: a::x;"]),
        ("second line", "use\ncrate::a::x as y;", vec!["use", "lib::a::x as y;"]),
        ("multiline group", "use {\n    crate::a::x as y,\n};", vec!["use {", "    lib::a::x as y,", "};"]),
        ("comment first", "/* use */ use crate::a::x as y;", vec!["/* use */ use lib::a::x as y;"]),
        ("standard library", "use std::a::x;", vec!["use std::a::x;"]),
        ("crate-named module", "use crates::a::x as y;", vec!["use crates::a::x as y;"]),
        ("crate prefix", "use crate_x::a;", vec!["use crate_x::a;"]),
        ("trailing note", "use crate::a::x; // crate::b", vec!["use lib::a::x; // crate::b"]),
        ("indented", "    use crate::a::x as y;", vec!["    use lib::a::x as y;"]),
        ("group both", "use {crate::a::x, crate::b::y};", vec!["use {lib::a::x, lib::b::y};"]),
        ("group second", "use {std::a::x, crate::b::y};", vec!["use {std::a::x, lib::b::y};"]),
        ("group nested", "use {crate::a::{x, y}, crate::b::z};", vec!["use {lib::a::{x, y}, lib::b::z};"]),
        ("group lines", "use {\n    std::a::x,\n    crate::b::y,\n};",
            vec!["use {", "    std::a::x,", "    lib::b::y,", "};"]),
    ] {
        let lines = text.lines().collect::<Vec<_>>();
        assert_eq!(respell_crate(&lines, "lib"), expected, "{name}");
    }
    assert_eq!(respell_crate(&["use {crate::a, crate::b};"], "longname"),
        vec!["use {longname::a, longname::b};"], "long lib");
}
