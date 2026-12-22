// codechi:test zit
// tests for python_insert_after.rs

use super::python_insert_after::python_insert_after;

#[test]
fn python_insert_after_rows() {
    let rows: [(&str, &[&str], usize); 7] = [
        ("empty file", &[], 0),
        ("code first", &["x = 1"], 0),
        ("comments then code", &["#!/usr/bin/env python3", "# -*- coding: utf-8 -*-", "", "x = 1"], 2),
        ("one-line docstring after blanks", &["", "\"\"\"Receipts.\"\"\"\r", "x = 1"], 2),
        ("prefixed docstring over lines", &["# c", "r'''Receipts.", "", "More.", "'''", "x = 1"], 5),
        ("docstring not closed", &["# c", "\"\"\"Receipts."], 1),
        ("a string that is not a docstring", &["'receipts'", "x = 1"], 0),
    ];
    for (name, lines, expected) in rows {
        assert_eq!(python_insert_after(lines), expected, "{name}");
    }
}
