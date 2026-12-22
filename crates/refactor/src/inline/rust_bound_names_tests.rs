// codechi:test zut
use super::rust_bound_names::rust_bound_names;

#[test]
fn rust_bindings() {
    for (text, expected) in [
        ("const STEP: i32 = 1;", vec!["STEP"]),
        ("use my::Vec;", vec!["Vec"]),
        ("use other::*;", vec!["*"]),
        ("use super::*;", vec!["*"]),
        ("mod t { use super::*; }", vec!["t"]),
        ("mod t { use self::*; }", vec!["t"]),
        ("type Vec = X;", vec!["Vec"]),
        ("trait Iterator {}", vec!["Iterator"]),
        ("union Bits { x: u32 }", vec!["Bits"]),
        ("macro_rules! vec { () => {} }", vec!["vec"]),
        ("struct Option;", vec!["Option"]),
        ("fn drop() {}", vec!["drop"]),
    ] {
        assert_eq!(rust_bound_names(text, true).unwrap(), expected, "{text}");
        assert_eq!(rust_bound_names(text, false), Ok(vec![]), "{text}");
    }
    for (text, expected) in [
        ("let f = &|STEP| 1;", Ok(vec!["f", "STEP"])),
        ("let f = &mut |STEP| 1;", Ok(vec!["f", "STEP"])),
        ("let f = async |STEP| 1;", Ok(vec!["f", "STEP"])),
        ("fn g(drop: fn(i32)) {}", Ok(vec!["drop"])),
        ("fn g() { let drop = handler; }", Ok(vec!["drop"])),
        ("fn g<T>(x: T) {}", Ok(vec!["T", "x"])),
        ("fn g<const N: usize, U>(x: U) {}", Ok(vec!["N", "U", "x"])),
        ("fn g(f: fn(String)) {}", Ok(vec!["f"])),
        ("fn g() { let Foo::Bar(x) = y; }", Ok(vec!["x"])),
        ("match o { None => 1, Some(v) => v }", Ok(vec!["v"])),
        ("fn g() { const STEP: i32 = 2; }", Ok(vec!["STEP"])),
        ("fn g() { static STEP: i32 = 2; }", Ok(vec!["STEP"])),
        ("fn g() { static mut STEP: i32 = 2; }", Ok(vec!["STEP"])),
        ("fn g() { struct Point { x: i32 } }", Ok(vec!["Point"])),
        ("fn g() { enum Color { Red } }", Ok(vec!["Color"])),
        ("fn g() { fn inner(n: i32) {} }", Ok(vec!["inner", "n"])),
        ("fn g() { use other::*; }", Ok(vec!["*"])),
        ("fn g() { use super::*; }", Ok(vec!["*"])),
        ("pub mod t { use super::*; }", Ok(vec![])),
        ("mod t {} m!(use super::*;)", Ok(vec!["*"])),
        ("fn g() { use crate::x::STEP; }", Ok(vec!["STEP"])),
        ("fn g() { use a::{b, c as d}; }", Ok(vec!["b", "d"])),
        ("const STEP: i32 = 1;", Ok(vec![])),
        ("mod t { use super::*; }", Ok(vec![])),
        ("Wrap { f: |STEP| 1 }", Ok(vec!["STEP"])),
        ("vec![|STEP| 1]", Ok(vec!["STEP"])),
        ("items.iter().map(|i| i + n).count()", Ok(vec!["i"])),
        (
            "fn g(a: i32, (b, c): (u8, u8)) { let STEP = 2; let Some(v) = o else { return }; for (k, w) in m {} }",
            Ok(vec!["a", "b", "c", "STEP", "v", "k", "w"]),
        ),
        ("match a { Some(v) => v, None => 0, Point { x: p, .. } => p }", Ok(vec!["v", "p"])),
        ("impl Display for Foo {}", Ok(vec![])),
        ("impl<T> S<T> { fn g(&self) {} }", Ok(vec!["T", "g"])),
        ("impl<const N: usize> S {}", Ok(vec!["N"])),
        ("trait Tr<T> { fn f(&self) {} }", Ok(vec!["T", "f"])),
        ("struct W<T, 'a, U> { x: T }", Ok(vec!["T", "U"])),
        ("type Vec<T> = X;", Ok(vec!["T"])),
        ("enum E<T> { A(T) }", Ok(vec!["T"])),
        ("union U<T> { x: T }", Ok(vec!["T"])),
        ("impl Foo<T> {}", Ok(vec![])),
        ("let s = a.union(b);", Ok(vec!["s"])),
        ("let z = a | b;", Ok(vec!["z"])),
        ("x != 0", Ok(vec![])),
        ("// let q = 1;", Ok(vec![])),
        ("fn f<'a>(s: &'a str) { 'q' }", Ok(vec!["s"])),
        ("/* /* x */ let y = z; */ move |a, b: Map<K, V>| a", Ok(vec!["a", "b"])),
        ("match x { Ok(ref y) if check(y) => {} Err(e) => e }", Ok(vec!["y", "e"])),
        ("if let Some(mut é) = x { let é: Foo = y; }", Ok(vec!["é"])),
        ("\"let a = b;", Err("an unclosed string")),
    ] {
        assert_eq!(rust_bound_names(text, false), expected.map(|v| v.into_iter().map(String::from).collect())
            .map_err(String::from), "{text}");
    }
}
