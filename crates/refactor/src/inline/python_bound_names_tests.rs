// codechi:test zut
use super::python_bound_names::python_bound_names;

#[test]
fn python_bindings() {
    for (text, expected) in [
        ("from math import *", vec!["*"]),
        ("max = 10", vec!["max"]),
        ("from m import max", vec!["max"]),
        ("def max(): pass", vec!["max"]),
        ("class C: pass", vec!["C"]),
    ] {
        assert_eq!(python_bound_names(text, true).unwrap(), expected, "{text}");
        assert_eq!(python_bound_names(text, false), Ok(vec![]), "{text}");
    }
    for (text, expected) in [
        ("with f() as (x, y):", Ok(vec!["x", "y"])),
        ("    x: T", Ok(vec!["x"])),
        ("def g(): STEP = 2", Ok(vec!["STEP"])),
        ("def g(): len = 2", Ok(vec!["len"])),
        ("def g(y: int): x = 1; STEP = 2; return inc(y)", Ok(vec!["y", "x", "STEP"])),
        ("class C: STEP = 2", Ok(vec!["STEP"])),
        ("    async with a as b: STEP = 2", Ok(vec!["b", "STEP"])),
        ("    (STEP, n) = pair", Ok(vec!["STEP", "n"])),
        ("    [a, b] = x", Ok(vec!["a", "b"])),
        ("    if ok: STEP = 2", Ok(vec!["STEP"])),
        ("    case STEP:", Ok(vec!["STEP"])),
        ("    case Point(x=a, y=b):", Ok(vec!["a", "b"])),
        ("[i * x for i in range(3)]", Ok(vec!["i"])),
        ("def g(a, b=1, *c, **d):\n    y = a\n    return f(y)\n", Ok(vec!["a", "b", "c", "d", "y"])),
        ("STEP = 1\nimport os\ndef inc(a):\n    return a + STEP\n", Ok(vec!["a"])),
        ("lambda self, x=f(a, b): x", Ok(vec!["self", "x"])),
        ("with open(path) as file:", Ok(vec!["file"])),
        ("except Exception as e:", Ok(vec!["e"])),
        ("if (result := f()):", Ok(vec!["result"])),
        ("    from math import *", Ok(vec!["*"])),
        ("    import numpy as np", Ok(vec!["np"])),
        ("    import a.b, c\n    from pkg import (x as y, z)", Ok(vec!["a", "c", "y", "z"])),
        ("    def g(x: T = y):\n        class C(Base): pass", Ok(vec!["g", "x", "C"])),
        ("    x: T = 0\n    y += 1\n    x = y", Ok(vec!["x", "y"])),
        ("'for z in'", Ok(vec![])),
        ("    # x = 1", Ok(vec![])),
        ("    a == b", Ok(vec![])),
        ("'unclosed", Err("an unclosed string")),
    ] {
        assert_eq!(python_bound_names(text, false), expected.map(|v| v.into_iter().map(String::from).collect())
            .map_err(String::from), "{text}");
    }
}
