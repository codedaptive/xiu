# Spec: what Code Chi Xiu asks Code Chi Ting

This is the contract between Code Chi Ting, which provides these answers, and Xiu, which calls them.

Each answer is a Ting MCP tool and a `ccting` command with `--json`, answered from the asker's own working folder as it is now (Ting's "always true" 1). Every answer that names a file also carries that file's **hash**: the SHA-256, lowercase hex, of its bytes on disk when Ting read it. If Ting's index for the file is behind the disk, the answer says `stale: true` and gives the disk hash, never an old one.

A **symbol id** is `<repo-relative path>::<qualified name>`, for example `crates/receipts/src/receipt/verdict.rs::Verdict` or `pkg/mod.py::Class.method`. The id is stable while the symbol's file and qualified name are unchanged. It is the same id Ting's overlay uses (Ting mission addition 2).

The three parts are built in order. Xiu's steps 2, 3 and 4 wait for each one.

## Part A: one symbol (Xiu step 2)

- **A1 `symbol <id or name>`** answers `{id, name, kind, file, start_line, end_line, start_byte, end_byte, hash, source}`.
  - A name matching more than one symbol answers `candidates[]`, each with the same fields except `source`.
  - For a Swift symbol, A1's span starts at its first attribute line (`@discardableResult`), so its attributes are
    inside A1.
  - An id in a file Ting does not index answers `{id, file, hash, not_indexed}`, with no lines, bytes or source. `not_indexed` is `true` or a reason
    string (ccting 1.1.8 sends a sentence); either means not indexed. Xiu prints its own reason, `<file> is not in
    Ting's index`, not Ting's string.
    A name in such a file answers not found.
  - This is also Ting mission addition 1, "the source of one symbol by id". Agents use it before Xiu exists: they read only those lines and then use their normal Edit.
- **A2 `symbols-in <file>`** answers every symbol in a file, with its lines, plus the file's hash. Xiu uses it to find a symbol's current lines after other edits in the same batch.
- **A3 `parse-check <path>`**, with the new content on standard input, answers `{parses: true}` or `{parses: false, errors:[{line, col, message}]}`. It uses the same parser Ting indexes with, writes nothing and changes no index.
- **A4 `changed <path>...`** tells Ting these files changed on disk. Ting re-reads them before its next answer about them, and answers `{accepted: [...]}`. It is the same thing its watcher would do, done at once.

## Part B: references and reachability (Xiu step 3)

- **B1 `references <id>`** answers every place the symbol is named:
  - **Known limit (Ting 1.1.8):** in a Go module with a `go.mod`, B1 answers not-indexed for a function in the same
    package, so Xiu's rename and delete refuse in every real Go module. Without a `go.mod`, uses in other files of the
    package come back unverified. Ting has been asked to fix both (creator); this line goes when Ting's fix ships.
  - each place is `{file, line, col, end_col, kind: definition|use|import|test-name, verified: true|false}`, with the hash of each file; `line` is 1-based, and `col` and `end_col` are counted from 0 in UTF-16 code units;
  - `test-name` is a test function whose own name contains the symbol's name as a whole word;
  - `verified: false` marks a place matched by name only (Ting mission addition 5).
  - Xiu renames only verified places and `test-name` places, and lists the unverified ones in its answer without touching them.
- **B2 `reachable <id>`** answers who reaches the symbol and from where:
  - `{reached: bool, by: [{id, file, line, kind: call|reference|test}], from_outside: bool}`;
  - `from_outside` is true when a caller is outside this repository's working folder, or crosses a workspace boundary Ting knows.
  - Xiu's `delete` refuses when `reached` is true, except for test-only callers under `allow_test_callers`, or when `from_outside` is true.
- **B3 `orphaned-by <id>...`** answers, for a set of symbols about to be deleted, which further symbols would then be reached by nothing. Xiu's `--cascade` repeats it until the set stops growing.

## Part C: move and inline (Xiu step 4; Rust and Python first)

- **C1 `module-path <file> <language>`** answers how other files name that file's items. Examples: `crate::receipts::receipt` in Rust, `pkg.mod` in Python. With it, Xiu writes the import lines itself.
- **C2 `imports <file>`** answers each import in the file: `{line, text, names[], from}`. Xiu edits imports by line, using this.
- **C3 `inline-check <id>`** answers whether a function is a candidate for inlining:
  - `{inlinable: true, body: "<one statement or expression>", params:[...]}`;
  - or `{inlinable: false, reason: defer|spawn|captures|multi-return|side-effect-arg|not-single-statement}`, together with each call site from B1 and, for each call site, whether any argument has side effects.

## Proposed: package boundaries and imports for Go, Swift and TypeScript (not contracted)

This section is a proposal to team Tessera, reviewed within Xiu's M3 (creator #8058, #8059). It is not part of the
contract above until Tessera accepts it. Xiu builds nothing on it before then. Each ask stands on its own.

1. **Package boundaries (B1, B2).**
   - A Go module (the folder holding `go.mod`) and a SwiftPM target (declared in `Package.swift`) are workspace
     boundaries.
   - `from_outside` is true when a caller is in another module or target.
   - Inside a Go module, B1 reports whether it is complete, with its `complete` flag, covering uses in other files of
     the same package and in other packages of the module. There is no guarantee of completeness; Xiu acts on the
     flag as it does for every B1 answer.
2. **C1 module path.**
   - `go`: the package import path, the module path from `go.mod` followed by the folder (`example.com/m/pkg`).
   - `swift`: the target's module name.
   - `typescript` and `tsx`: the file's path without its extension, given relative to the asking file
     (`./a/b`, `../c`).
3. **C2 imports.** The same `{line, text, names[], from}` for:
   - `go`: each `import "p"` and each line of a grouped `import ( ... )`. `from` is the path; `names` holds the alias,
     `_` or `.` when one is given, and is empty otherwise, since a Go import binds the package.
   - `swift`: `import M` and `import <kind> M.X`, with any attribute such as `@testable` kept in `text`.
   - `typescript` and `tsx`: `import {a, b as c} from "x"`, default imports, `import * as n from "x"`,
     `import type`, and `export ... from "x"`, over one line or several. `line` is the first line.
4. **C3 inline verdict** for `go`, `swift`, `typescript` and `tsx`, with the same fields and reasons as above.

## Xiu's Ting interface

The `ting` crate exposes a `Ting` trait with `answers(part)` and the typed calls `symbol`, `symbols_in`,
`parse_check`, `changed`, `references`, `reachable`, `orphaned_by`, `module_path`, `imports` and `inline_check`.
`LiveTing` implements it using the crate's live calls. The existing typed free functions remain available.

With the `test-support` feature, `FakeTing` supplies configured answers without running Ting; it records `changed`
paths. Its public `parse_check_paths: RefCell<Vec<String>>` starts empty and records each `parse_check` path in
call order before answering, including calls that return an error. Missing configured lookups return `NotAvailable`,
while an unconfigured parse check succeeds and an
unconfigured `changed` accepts its paths. `unavailable_parts` is a public list of parts, empty by default;
`answers(part)` is false if `unavailable` is true or the part is in that list, and true otherwise. The feature
also exports `ting_contract` and `CONTRACT_REPO` for the shared client contract suite.

## Freshness

Ting checks a file's content hash when it answers about the file, and re-indexes the file only when its size or
modification time differs from what it indexed. A file changed with the same size and modification time keeps its
old index entries until it is re-indexed. Xiu's stale and index-behind refusals rest on this rule.

## Not part of this contract

- Ting edits nothing and writes no file. Xiu writes.
- Ting keeps no record of what Xiu did beyond re-reading the changed files (A4).
