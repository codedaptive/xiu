# Spec: what Code Chi Xiu asks Code Chi Ting

This is the contract between Code Chi Ting, which provides these answers, and Xiu, which calls them.

Each answer is a Ting MCP tool and a `ccting` command with `--json`, answered from the asker's own working folder as it is now (Ting's "always true" 1). Every answer that names a file also carries that file's **hash**: the SHA-256, lowercase hex, of its bytes on disk when Ting read it. If Ting's index for the file is behind the disk, the answer says `stale: true` and gives the disk hash, never an old one.

A **symbol id** is `<repo-relative path>::<qualified name>`, for example `crates/receipts/src/receipt/verdict.rs::Verdict` or `pkg/mod.py::Class.method`. The id is stable while the symbol's file and qualified name are unchanged. It is the same id Ting's overlay uses (Ting mission addition 2).

The three parts are built in order. In [the mission’s steps](MISSION-xiu.md#steps-one-at-a-time), “no stand-in for
Ting” applies to live operation and acceptance, not to unit tests.

For steps 2 to 4, build Xiu’s part independently and use supplied Ting answers in unit tests. Only live support
waits for the matching answers on Ting’s develop. Acceptance uses real Ting.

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
  - or `{inlinable: false, reason}`, together with each call site from B1 and, for each call site, whether any argument has side effects.
    The base reasons are `defer`, `spawn`, `captures`, `multi-return`, `side-effect-arg` and `not-single-statement`.
    The M3 section below gives the additional reasons and their triggers.

## M3: package boundaries, imports and inline for Go, Swift and TypeScript

For `move` and `inline`, Xiu implements the four items below independently, including TSX. Unit tests supply the
answers and cover both successful changes and refusals that leave files unchanged. Policy restrictions remain
configurable. A setting cannot supply a missing Ting answer.

These are Xiu's requirements, not a claim that Ting supplies the answers. Ting's recursive graph work comes first.
Each live operation waits only for the answers it needs. Supplied answers do not prove language support.
See [Status](../../README.md#status) for Ting's coverage.

1. **Package boundaries (B1, B2).**
   - A Go module's unit is the folder holding its `go.mod`; a nested `go.mod` makes its own unit. A SwiftPM target's
     unit is its source folder as `Package.swift` declares it (`Sources/<name>`, `Tests/<name>`, or its `path:`).
     A file's unit is the deepest unit folder holding it.
   - Ting reads `Package.swift` without running it, taking only literal `name:` and `path:` arguments. A target it
     cannot read that way gives no unit, so no crossing is claimed there. A file outside every SwiftPM target is in
     no unit.
   - `from_outside` is true when a caller is in another unit.
   - B1 and B2 report `completeness: {complete, reasons}`. Read `completeness.complete` and the reasons, not a
     top-level flag. Go package scope alone guarantees neither verification nor completeness. For `F()` in the
     same package, `pkg.F()` across packages and method calls alike, use each B1 place's `verified` value.
     A verified place does not make an incomplete answer complete.
2. **C1 module path.**
   - `go`: a found answer gives `module_path` and `package_name` side by side. `module_path` joins the `module`
     line of the nearest `go.mod` to the folder relative to it. `package_name` is the declared name: a file at
     `example.com/m/pkg` with `package tools` gives `package_name: "tools"`, not `"pkg"`. A `main` package, an
     external `_test` package or a file in no module answers `null` with `not_found`.
   - `swift`: the module name of the SwiftPM target holding the file; a file in no target answers `null` with
     `not_found`.
   - `typescript` and `tsx`: the file's path relative to the index root, without its extension. An `index` file is
     answered as it stands (`a/b/index`). C1 takes no asking file: Xiu writes the `./` or `../` specifier from each
     importer itself.
     - Xiu reads the importer's resolution mode: `moduleResolution` (else `module`) from the nearest `tsconfig.json`
       above it, following `extends` files by path. An `extends` that names a package, or a `tsconfig.json` Xiu cannot
       read, refuses the move, naming the file.
     - Under `node16`, `node18`, `node20` or `nodenext` Xiu writes the emitted extension (`.js` for a `.ts` or `.tsx`
       target, `.mjs` for `.mts`, `.cjs` for `.cts`) and keeps `/index`.
     - Xiu keeps `/index` by default, including when there is no `tsconfig.json` or the resolution mode is not
       listed here. It drops `/index` only under `node10` or `bundler` and only when the importer's other relative
       imports name a folder. The resulting folder specifier takes no extension.
     - When neither rule above determines the extension, including with no `tsconfig.json`, Xiu looks only at
       that file's other relative imports, excluding those being rewritten. The styles are emitted (`.js`, `.jsx`,
       `.mjs`, `.cjs`), source (`.ts`, `.tsx`, `.mts`, `.cts`) and omitted. Other suffixes do not count.
       With one style, use it for the target; with none, omit the extension.
       If Xiu finds more than one style in that importer (for example `./a.js` and `./b`), it refuses the whole
       move before writing (exit 1), naming the importing file and reporting `ambiguous relative import extensions`.
       Different importers may use different styles.
     - tsconfig `paths` and `baseUrl` aliases and package `exports` are not C1's.
3. **C2 imports.** Each import statement as written and unresolved, in the shape `{line, text, names[], from}`;
   `line` is the first line of a statement over several lines:
   - `go`: single and grouped `import`. `from` is the path; `names` holds the alias, `_` or `.` when one is given, and
     is empty otherwise, since a Go import binds the package.
   - `swift`: `import M` gives `from: null, names: [M]`; `import <kind> M.X` gives `from: M, names: [X]`. The kind and
     any attribute (`@testable`, `@_exported`) stay in `text`.
   - `typescript` and `tsx`: default, named with `as`, namespace, `import type`, side-effect `import "x"`
     (`names: []`), re-exports (`export ... from "x"`) and `import x = require("x")`. `names` gives each binding as
     written: `d`, `b as c`, `* as n`, `type A`. A `require()` call or a dynamic `import()` is not a statement and is
     not listed.
4. **C3 inline verdict** for `go`, `swift`, `typescript` and `tsx`, with the fields above. A method's receiver
   leads `params` and Xiu substitutes the call's receiver. Keep the `text` of a written receiver, including a Go
   receiver and Rust or Python `self`. Only an implicit receiver with no written parameter, such as TypeScript
   `this` or Swift `self`, has `{name, text: null}`. Missing `text` is not `null`. The refusal reasons are:
   - `defer`: Go `defer` and `recover`; Swift `defer`; `async` functions in Swift and TypeScript; TypeScript
     generators (`function*`).
   - `spawn`: Go a `go` statement.
   - `captures`: a closure capturing a local, in each language.
   - `multi-return`: Go more than one result or named results; a return from more than one place; a propagating Swift
     `try` (not `try?` or `try!`) in the body.
   - `side-effect-arg`: an argument that is not one of these forms:
     - Go: a literal, `nil`, `true`, `false`, a name, `&x`;
     - Swift: a literal, `nil`, `true`, `false`, a name, `&x`;
     - TypeScript: a literal, `null`, `undefined`, `true`, `false`, a name, `x!`, `x as T`.
   - `not-single-statement`: a body that is not one statement or expression:
     - Go: `var`, `:=`, an assignment, `if`, `for`, `switch`, `goto` or a label;
     - Swift: `let` or `var`, `guard`, `if` or `switch` used as a statement, `throw`;
     - TypeScript: a declaration, `if`, `for`, `throw`.
   - `inout` (new): Swift `inout` parameters, and `mutating` methods with them.
   - `receiver` (new): the call's or the module's context: TypeScript `arguments`, `super`, `this` in a function that
     is not a method, `import.meta` and `new.target`; Swift `#function`, `#line`, `#file` and `#fileID`.

   Two further C3 refusals apply in every language, including Rust and Python, only for actual uses in the body:
   - `generic`: the body uses the function's own type parameter, for example `T::default()`. Declaring `T` or
     using it only in the signature does not trigger this refusal.
   - `private-name`: the body uses a binding private to its module. A private declaration alone, or a reference
     to a different binding with the same spelling, does not trigger this refusal.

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
