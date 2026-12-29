# ting: conditions

Each line names a condition a function of the ting crate must meet and the test or contract-check function that checks it. Most sections cover public functions and types. Paths are relative to `crates/ting`.
Crate-internal functions are listed where their tests carry conditions: the `*_with` seams, `run_ccting`, `locate_ccting`, the process helpers and the parse functions.
The `tests/` targets also check four pieces of `tests/support`: `ScratchState::drop`, `retry_teardown`, `remove_scratch` and `bounded_within`.

## answers

- Part A is unavailable when PATH contains only an empty directory: `tests/availability.rs::empty_path_makes_ting_unavailable` (row: A)
- Part B is unavailable when PATH contains only an empty directory: `tests/availability.rs::empty_path_makes_ting_unavailable` (row: B)
- Part C is unavailable when PATH contains only an empty directory: `tests/availability.rs::empty_path_makes_ting_unavailable` (row: C)

## answers_with

- A missing executable makes part A unavailable: `src/client/answers_with_tests.rs::answers_with_rows` (row: A not found)
- A missing executable skips the help probe: `src/client/answers_with_tests.rs::answers_with_rows` (row: A not found)
- A failed help probe makes part A unavailable: `src/client/answers_with_tests.rs::answers_with_rows` (row: A help not exit 0)
- A failed help probe runs only once: `src/client/answers_with_tests.rs::answers_with_rows` (row: A help not exit 0)
- Listing all A commands makes part A available: `src/client/answers_with_tests.rs::answers_with_rows` (row: A all listed)
- Checking an available part A reads help once: `src/client/answers_with_tests.rs::answers_with_rows` (row: A all listed)
- Listing all B commands makes part B available: `src/client/answers_with_tests.rs::answers_with_rows` (row: B all listed)
- Checking an available part B reads help once: `src/client/answers_with_tests.rs::answers_with_rows` (row: B all listed)
- Listing only A and B commands leaves part C unavailable: `src/client/answers_with_tests.rs::answers_with_rows` (row: C none listed)
- Checking for absent C commands reads help once: `src/client/answers_with_tests.rs::answers_with_rows` (row: C none listed)

## listed_commands

- Options before the Commands table are excluded: `src/client/listed_commands_tests.rs::listed_commands_rows` (row: real excerpt)
- Command names retain their order and hyphens: `src/client/listed_commands_tests.rs::listed_commands_rows` (row: real excerpt)
- A pipe separates the daemon and daemons aliases: `src/client/listed_commands_tests.rs::listed_commands_rows` (row: real excerpt)
- Wrapped descriptions do not contribute names: `src/client/listed_commands_tests.rs::listed_commands_rows` (row: real excerpt)
- Arguments after a command name are excluded: `src/client/listed_commands_tests.rs::listed_commands_rows` (row: real excerpt)
- A whitespace-only line ends the table even if more indented names follow: `src/client/listed_commands_tests.rs::listed_commands_rows` (row: table ends at blank line)
- Unindented lines are not commands: `src/client/listed_commands_tests.rs::listed_commands_rows` (row: short indentation)
- A single leading space is insufficient for a command: `src/client/listed_commands_tests.rs::listed_commands_rows` (row: short indentation)
- Help without a Commands table yields no names: `src/client/listed_commands_tests.rs::listed_commands_rows` (row: no Commands table)
- Empty help yields no names: `src/client/listed_commands_tests.rs::listed_commands_rows` (row: empty)

## lists_part

- Absent help cannot establish availability: `src/client/lists_part_tests.rs::lists_part_rows` (row: help did not exit 0)
- All required names suffice even in a different order: `src/client/lists_part_tests.rs::lists_part_rows` (row: lists all of A)
- Mentioning changed in a description cannot supply a missing command: `src/client/lists_part_tests.rs::lists_part_rows` (row: changed missing)
- An empty required command list fails even with valid help: `src/client/lists_part_tests.rs::lists_part_rows` (row: no commands)

## Part::commands

- Part A requires exactly symbol, symbols-in, parse-check and changed in that order: `src/client/part_commands_tests.rs::commands` (row: A)
- Part B requires exactly references, reachable and orphaned-by in that order: `src/client/part_commands_tests.rs::commands` (row: B)
- Part C requires exactly module-path, imports and inline-check in that order: `src/client/part_commands_tests.rs::commands` (row: C)

## probe_args

- The probe passes only --help: `src/client/probe_args_tests.rs::probe_args_rows`

## ting_contract

- The fixture causes exactly one changed request containing only src/lib.rs: `src/client/ting_contract_tests.rs::ting_contract_accepts_fixture_answers`
- A fake with unavailable set answers no part and ting_contract panics with answers: unavailable A: `src/client/ting_contract_tests.rs::ting_contract_rejects_unavailable` (row: all parts unavailable)
- A fake with only part A listed unavailable answers B and C but not A, and ting_contract panics with answers: unavailable A: `src/client/ting_contract_tests.rs::ting_contract_rejects_unavailable` (row: part A unavailable)
- A fake with only part B listed unavailable answers A and C but not B, and ting_contract panics with answers: unavailable B: `src/client/ting_contract_tests.rs::ting_contract_rejects_unavailable` (row: part B unavailable)
- A fake with only part C listed unavailable answers A and B but not C, and ting_contract panics with answers: unavailable C: `src/client/ting_contract_tests.rs::ting_contract_rejects_unavailable` (row: part C unavailable)

## FakeTing

- No calls leave the path list empty: `src/client/fake_ting_tests.rs::fake_ting_records_parse_check_paths` (row: no calls)
- Two calls record a.rs then b.rs in call order: `src/client/fake_ting_tests.rs::fake_ting_records_parse_check_paths` (row: two calls in order)
- An error answer still records the path: `src/client/fake_ting_tests.rs::fake_ting_records_parse_check_paths` (row: error answer)
- Recording the path preserves the configured error: `src/client/fake_ting_tests.rs::fake_ting_records_parse_check_paths` (row: error answer)

## LiveTing

- The live client answers part A: `tests/contract_live.rs::contract_live` (checked in `src/client/ting_contract.rs::ting_contract`)
- The live client answers part B: `tests/contract_live.rs::contract_live` (checked in `src/client/ting_contract.rs::ting_contract`)
- The live client answers part C: `tests/contract_live.rs::contract_live` (checked in `src/client/ting_contract.rs::ting_contract`)
- Looking up plus_one finds a symbol named plus_one: `tests/contract_live.rs::contract_live`
- The found plus_one is a function: `tests/contract_live.rs::contract_live`
- The found plus_one belongs to src/lib.rs: `tests/contract_live.rs::contract_live`
- The duplicate name returns exactly two ambiguous candidates: `tests/contract_live.rs::contract_live`
- Looking up nope_nothing returns NotFound: `tests/contract_live.rs::contract_live`
- The symbol list for src/lib.rs includes plus_one: `tests/contract_live.rs::contract_live` (checked in `src/client/ting_contract.rs::check_symbols`)
- The symbol list for src/lib.rs includes caller: `tests/contract_live.rs::contract_live` (checked in `src/client/ting_contract.rs::check_symbols`)
- The symbol list for src/lib.rs includes duplicate: `tests/contract_live.rs::contract_live` (checked in `src/client/ting_contract.rs::check_symbols`)
- Listing src/missing.rs returns NotFound: `tests/contract_live.rs::contract_live`
- A valid Rust function returns Parses: `tests/contract_live.rs::contract_live`
- Broken Rust returns at least one syntax error: `tests/contract_live.rs::contract_live`
- Every reported syntax error has a positive line number: `tests/contract_live.rs::contract_live`
- References to plus_one include a place in src/lib.rs: `tests/contract_live.rs::contract_live`
- References to nope_nothing return NotFound: `tests/contract_live.rs::contract_live`
- Reachability marks plus_one reached: `tests/contract_live.rs::contract_live`
- Reachability names src/lib.rs::caller among the callers: `tests/contract_live.rs::contract_live`
- The orphan query for caller returns only src/lib.rs::caller in ids: `tests/contract_live.rs::contract_live`
- The orphan query for nope_nothing returns NotFound: `tests/contract_live.rs::contract_live`
- The Rust module path for src/other.rs is crate::other: `tests/contract_live.rs::contract_live`
- Imports of src/lib.rs include the exact line use std::cmp::max;: `tests/contract_live.rs::contract_live`
- Inline checking plus_one gives an inlinable verdict: `tests/contract_live.rs::contract_live`
- The changed answer accepts src/lib.rs: `tests/contract_live.rs::contract_live`

## ChangedAnswer

- A mixed answer retains the accepted src/a.rs: `src/changed_answer_tests.rs::changed_answer_rows` (row: x.rs)
- A refusal retains the path x.rs: `src/changed_answer_tests.rs::changed_answer_rows` (row: x.rs)
- A refusal retains the reason outside the folder: `src/changed_answer_tests.rs::changed_answer_rows` (row: x.rs)
- An extra changed count is ignored: `src/changed_answer_tests.rs::changed_answer_rows` (row: x.rs)
- Two accepted paths retain their order: `src/changed_answer_tests.rs::changed_answer_rows` (row: src/b.rs)
- Missing refused defaults to an empty list: `src/changed_answer_tests.rs::changed_answer_rows` (row: src/b.rs)

## InlineCheckAnswer

- The answer retains the plus_one id: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: inlinable, one stale file, a call site of kind use)
- An inlinable verdict retains the expression x + 1: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: inlinable, one stale file, a call site of kind use)
- A named parameter retains its name and typed text: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: inlinable, one stale file, a call site of kind use)
- The verified use retains its file and span at line 11 columns 44 to 52: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: inlinable, one stale file, a call site of kind use)
- The call site has no side effects: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: inlinable, one stale file, a call site of kind use)
- The use kind decodes as Use: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: inlinable, one stale file, a call site of kind use)
- A stale file retains its path and null hash: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: inlinable, one stale file, a call site of kind use)
- An incomplete answer retains the not-indexed reason and detail: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: inlinable, one stale file, a call site of kind use)
- An extra indexState is ignored: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: inlinable, one stale file, a call site of kind use)
- A side-effect-arg refusal decodes as SideEffectArg: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: refused, a call site with side effects and no kind)
- The verified call retains its file and span at line 9 columns 44 to 52: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: refused, a call site with side effects and no kind)
- The call site reports side effects: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: refused, a call site with side effects and no kind)
- Missing call kind gives None: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: refused, a call site with side effects and no kind)
- The current file retains its hash: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: refused, a call site with side effects and no kind)
- A refusal retains incomplete coverage and the not-indexed detail: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: refused, a call site with side effects and no kind)
- A spawn refusal decodes as Spawn: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: completeness absent)
- Missing completeness gives None: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: completeness absent)
- A refusal can have no call sites: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: completeness absent)
- A null parameter name gives None: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: inlinable, a pattern parameter with name null)
- A pattern parameter retains its tuple text: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: inlinable, a pattern parameter with name null)
- An inlinable answer can have empty file and call lists: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: inlinable, a pattern parameter with name null)
- An inlinable answer missing its body gives Unreadable: `src/inline_check_answer_tests.rs::inline_check_answer_rows` (row: inlinable without body)

## OrphanedByAnswer

- The query ids retain src/lib.rs::caller: `src/orphaned_by_answer_tests.rs::orphaned_by_answer_rows` (row: two orphans)
- The single-line leaf retains its identity, function kind, file and line 2: `src/orphaned_by_answer_tests.rs::orphaned_by_answer_rows` (row: two orphans)
- The multiline deep retains its identity, function kind, file and lines 8 to 10: `src/orphaned_by_answer_tests.rs::orphaned_by_answer_rows` (row: two orphans)
- The orphan list keeps leaf before deep: `src/orphaned_by_answer_tests.rs::orphaned_by_answer_rows` (row: two orphans)
- The current file retains its hash: `src/orphaned_by_answer_tests.rs::orphaned_by_answer_rows` (row: two orphans)
- The answer is complete with no reasons: `src/orphaned_by_answer_tests.rs::orphaned_by_answer_rows` (row: two orphans)
- An extra staleFiles list is ignored: `src/orphaned_by_answer_tests.rs::orphaned_by_answer_rows` (row: two orphans)
- An empty orphan list still yields an answered lookup: `src/orphaned_by_answer_tests.rs::orphaned_by_answer_rows` (row: none orphaned)
- A stale file retains its hash and stale flag: `src/orphaned_by_answer_tests.rs::orphaned_by_answer_rows` (row: stale file keeps its orphan)
- The orphan from the stale file remains in the answer: `src/orphaned_by_answer_tests.rs::orphaned_by_answer_rows` (row: stale file keeps its orphan)

## ReachableAnswer

- The answer retains the helper id: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: call and test)
- Call and test entries mark the helper reached: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: call and test)
- The call retains the caller id and file at line 6: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: call and test)
- The test retains the helper_works id and file at line 11: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: call and test)
- The call precedes the test: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: call and test)
- Local reach keeps from_outside false: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: call and test)
- The current file retains its hash: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: call and test)
- The answer is complete with no reasons: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: call and test)
- An extra indexState is ignored: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: call and test)
- A file-level reference preserves a null id: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: file-level reference has a null id)
- The reference retains its file and line 1: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: file-level reference has a null id)
- An unreached symbol keeps reached false: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: not reached)
- An unreached symbol has an empty by list: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: not reached)
- An outside caller keeps from_outside true: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: from outside)
- A stale file retains its hash and stale flag: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: stale file keeps its entry)
- A stale caller remains in the by list: `src/reachable_answer_tests.rs::reachable_answer_rows` (row: stale file keeps its entry)

## ReferencesAnswer

- The answer retains the helper id: `src/references_answer_tests.rs::references_answer_rows` (row: four kinds, one unverified, unknown keys ignored)
- The verified definition retains its file and span at line 4 columns 3 to 9: `src/references_answer_tests.rs::references_answer_rows` (row: four kinds, one unverified, unknown keys ignored)
- The verified use retains its file and span at line 6 columns 4 to 10: `src/references_answer_tests.rs::references_answer_rows` (row: four kinds, one unverified, unknown keys ignored)
- The unverified import retains its file and span at line 1 columns 13 to 19: `src/references_answer_tests.rs::references_answer_rows` (row: four kinds, one unverified, unknown keys ignored)
- The verified test-name retains its file and span at line 11 columns 7 to 19: `src/references_answer_tests.rs::references_answer_rows` (row: four kinds, one unverified, unknown keys ignored)
- Places retain input order rather than line order: `src/references_answer_tests.rs::references_answer_rows` (row: four kinds, one unverified, unknown keys ignored)
- The current file retains its hash: `src/references_answer_tests.rs::references_answer_rows` (row: four kinds, one unverified, unknown keys ignored)
- Extra indexState and staleFiles keys are ignored: `src/references_answer_tests.rs::references_answer_rows` (row: four kinds, one unverified, unknown keys ignored)
- A stale file remains listed with its hash: `src/references_answer_tests.rs::references_answer_rows` (row: stale file listed, no places)
- An empty places list is accepted: `src/references_answer_tests.rs::references_answer_rows` (row: stale file listed, no places)
- Missing reasons on a complete answer default to an empty list: `src/references_answer_tests.rs::references_answer_rows` (row: stale file listed, no places)
- A deleted stale file retains its path with no hash: `src/references_answer_tests.rs::references_answer_rows` (row: deleted file has a null hash)
- An incomplete answer retains complete false: `src/references_answer_tests.rs::references_answer_rows` (row: incomplete with a known and an unknown reason)
- The not-indexed reason retains the Cargo.toml detail: `src/references_answer_tests.rs::references_answer_rows` (row: incomplete with a known and an unknown reason)
- An unknown cut-short reason retains its name and limit 500 detail: `src/references_answer_tests.rs::references_answer_rows` (row: incomplete with a known and an unknown reason)
- Reasons retain their order: `src/references_answer_tests.rs::references_answer_rows` (row: incomplete with a known and an unknown reason)
- An incomplete answer can have no files: `src/references_answer_tests.rs::references_answer_rows` (row: incomplete with a known and an unknown reason)
- A staleFiles entry does not override a false per-file stale flag: `src/references_answer_tests.rs::references_answer_rows` (row: staleFiles is not the marker)

## TingError

- NotAvailable identifies Code Chi Ting as unavailable: `src/ting_error_display_tests.rs::ting_error_display_rows` (row: NotAvailable)
- A failed command displays exit 1: `src/ting_error_display_tests.rs::ting_error_display_rows` (row: Some(1))
- Failure text trims leading and trailing stderr whitespace: `src/ting_error_display_tests.rs::ting_error_display_rows` (row: Some(1))
- A missing exit code displays exit signal: `src/ting_error_display_tests.rs::ting_error_display_rows` (row: killed)
- Signal failure text drops the trailing stderr newline: `src/ting_error_display_tests.rs::ting_error_display_rows` (row: killed)
- An unreadable answer displays the parse detail including line and column: `src/ting_error_display_tests.rs::ting_error_display_rows` (row: Unreadable)
- An outside-index refusal names /tmp/parent as the wrong index: `src/ting_error_display_tests.rs::ting_error_display_rows` (row: OutsideRepo)

## check_index_root

- A matching index folder passes: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: matching folder)
- A parent index gives OutsideRepo: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: parent folder)
- The refusal identifies the parent folder: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: parent folder)
- A match in the second layer suffices: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: second layer matches)
- An answer without indexState passes the root check: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: no indexState)
- Layers with missing or null folders give OutsideRepo with an empty index: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: layers without folder strings)
- Non-JSON text passes the root check: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: not JSON)
- An empty layer list gives OutsideRepo with an empty index: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: empty indexState)
- A plain drive path matches a verbatim root: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: plain answer, verbatim root)
- A verbatim drive path matches a plain root: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: verbatim answer, plain root)
- Drive letter case does not affect a match: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: drive letter case)
- A plain UNC path matches a verbatim UNC root: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: plain UNC answer, verbatim UNC root)
- A verbatim UNC path matches a plain UNC root: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: verbatim UNC answer, plain UNC root)
- Another folder on the same drive gives OutsideRepo naming that folder: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: other folder, verbatim root)
- The same folder on another drive gives OutsideRepo naming the other path: `src/parse/check_index_root_tests.rs::check_index_root_rows` (row: other drive, verbatim root)

## InlineVerdict::try_from

- An inlinable verdict keeps the expression body: `src/parse/inline_verdict_try_from_tests.rs::inline_verdict_try_from_rows` (row: inlinable with body and params)
- An inlinable verdict keeps the parameter name and typed text: `src/parse/inline_verdict_try_from_tests.rs::inline_verdict_try_from_rows` (row: inlinable with body and params)
- Missing parameters yield an empty list without losing the body: `src/parse/inline_verdict_try_from_tests.rs::inline_verdict_try_from_rows` (row: inlinable, params missing)
- An inlinable verdict without a body fails conversion: `src/parse/inline_verdict_try_from_tests.rs::inline_verdict_try_from_rows` (row: inlinable, body missing)
- A refusal keeps its Defer reason: `src/parse/inline_verdict_try_from_tests.rs::inline_verdict_try_from_rows` (row: refused with reason)
- A refusal without a reason fails conversion: `src/parse/inline_verdict_try_from_tests.rs::inline_verdict_try_from_rows` (row: refused, reason missing)

## not_found_or_candidates

- NotFound takes precedence over an empty candidate list: `src/parse/not_found_or_candidates_tests.rs::not_found_or_candidates_rows` (row: not found before candidates)
- NotFound keeps the message: `src/parse/not_found_or_candidates_tests.rs::not_found_or_candidates_rows` (row: not found before candidates)
- One candidate yields Ambiguous: `src/parse/not_found_or_candidates_tests.rs::not_found_or_candidates_rows` (row: ambiguous)
- The candidate retains its id, name, kind and file: `src/parse/not_found_or_candidates_tests.rs::not_found_or_candidates_rows` (row: ambiguous)
- The candidate retains its line and byte bounds: `src/parse/not_found_or_candidates_tests.rs::not_found_or_candidates_rows` (row: ambiguous)
- The candidate retains its hash: `src/parse/not_found_or_candidates_tests.rs::not_found_or_candidates_rows` (row: ambiguous)
- An id alone in a candidate gives Unreadable: `src/parse/not_found_or_candidates_tests.rs::not_found_or_candidates_rows` (row: candidate missing place)
- An answer with neither field yields no lookup outcome: `src/parse/not_found_or_candidates_tests.rs::not_found_or_candidates_rows` (row: neither)
- A numeric not_found gives Unreadable: `src/parse/not_found_or_candidates_tests.rs::not_found_or_candidates_rows` (row: non-string not_found)

## parse_answer

- A valid object decodes the requested name: `src/parse/parse_answer_tests.rs::parse_answer_rows` (row: name)
- A missing name gives Unreadable with the field and location at line 1 column 11: `src/parse/parse_answer_tests.rs::parse_answer_rows` (row: other)
- Invalid JSON gives Unreadable with the expected identifier error at line 1 column 2: `src/parse/parse_answer_tests.rs::parse_answer_rows` (row: not json)

## parse_imports

- A not_found message without a file gives Unreadable: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: not found without file)
- A stale hash without a file gives Unreadable: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: stale without file)
- A file and hash without imports give Unreadable: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: found without imports)
- Found keeps the Rust file and hash: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: rust, a path and an empty from)
- Rust import lines retain their numbers, text and order: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: rust, a path and an empty from)
- Grouped names keep their paths and aliases: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: rust, a path and an empty from)
- A grouped import keeps its source path: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: rust, a path and an empty from)
- An empty source stays an empty string rather than None: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: rust, a path and an empty from)
- Absent file metadata yields no files list: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: rust, a path and an empty from)
- A null Python source becomes None: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: python, from null, relative and multi-line)
- A relative import keeps the dot source: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: python, from null, relative and multi-line)
- Python names retain dotted paths and aliases: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: python, from null, relative and multi-line)
- A multiline import keeps its line breaks and indentation: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: python, from null, relative and multi-line)
- The multiline import starts on line three and keeps its names in order: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: python, from null, relative and multi-line)
- An unindexed file yields Found with no imports: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: not indexed)
- Found keeps the not_indexed explanation: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: not indexed)
- A null hash yields Found with no hash and no imports: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: not on disk, hash null)
- A stale answer needs no imports and keeps the file and disk hash: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: stale)
- Found keeps the per-file path, hash and false stale flag alongside imports: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: found, with files)
- Unsupported keeps the language refusal text: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: unsupported language)
- An omitted hash yields NotFound with no hash: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: not found, no hash key (Ting's shape))
- NotFound retains the relative path and message: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: not found, no hash key (Ting's shape))
- NotFound takes precedence over stale: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: not found, with a hash)
- NotFound retains a supplied hash: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: not found, with a hash)
- Truncated imports JSON gives Unreadable: `src/parse/parse_imports_tests.rs::parse_imports_rows` (row: malformed)

## parse_inline_check

- Stale keeps the disk hash: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: stale)
- Stale bypasses the checked lookup: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: stale)
- Unsupported keeps the struct id: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: unsupported struct)
- Unsupported keeps the struct refusal reason: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: unsupported struct)
- An unsupported struct bypasses the checked lookup: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: unsupported struct)
- An unsupported language yields Unsupported without an id: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: unsupported language)
- Unsupported keeps the language refusal reason: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: unsupported language)
- An unsupported language bypasses the checked lookup: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: unsupported language)
- A stale answer without a hash gives Unreadable: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: stale without hash)
- A stale answer without a hash bypasses the checked lookup: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: stale without hash)
- A boolean unsupported reason gives Unreadable: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: non-string unsupported)
- An invalid unsupported reason bypasses the checked lookup: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: non-string unsupported)
- Truncated inline JSON gives Unreadable: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: malformed)
- Malformed input bypasses the checked lookup: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: malformed)
- An ordinary answer reaches the checked lookup unchanged: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: checked)
- The checked lookup result is wrapped in Checked: `src/parse/parse_inline_check_tests.rs::parse_inline_check_rows` (row: checked)

## parse_lookup

- Duplicate message keys give Unreadable: `src/parse/parse_lookup_tests.rs::parse_lookup_rows` (row: duplicate message)
- An ordinary answer missing the requested id gives Unreadable: `src/parse/parse_lookup_tests.rs::parse_lookup_rows` (row: answer missing id)
- NotFound takes precedence over empty candidates and retains the quoted name: `src/parse/parse_lookup_tests.rs::parse_lookup_rows` (row: not found)
- Ambiguous retains both entries for one id: `src/parse/parse_lookup_tests.rs::parse_lookup_rows` (row: ambiguous, one id twice)
- Candidate order and distinct line and byte ranges survive: `src/parse/parse_lookup_tests.rs::parse_lookup_rows` (row: ambiguous, one id twice)
- Both candidates retain the symbol identity and hash: `src/parse/parse_lookup_tests.rs::parse_lookup_rows` (row: ambiguous, one id twice)
- An ordinary answer yields Answered with the id despite extra index fields: `src/parse/parse_lookup_tests.rs::parse_lookup_rows` (row: answered)
- Guidance yields NotCaughtUp with its message: `src/parse/parse_lookup_tests.rs::parse_lookup_rows` (row: not caught up)
- Guidance keeps the false completeness flag: `src/parse/parse_lookup_tests.rs::parse_lookup_rows` (row: not caught up)
- Guidance retains the unknown not-run reason and detail: `src/parse/parse_lookup_tests.rs::parse_lookup_rows` (row: not caught up)
- A message without completeness gives Unreadable even with an id: `src/parse/parse_lookup_tests.rs::parse_lookup_rows` (row: message without completeness)
- Truncated lookup JSON gives Unreadable: `src/parse/parse_lookup_tests.rs::parse_lookup_rows` (row: malformed)

## parse_module_path

- A Go package name is retained independently of its import path: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: go package name differs from import path)
- An absent Go package name yields None: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: go package name absent)
- A module miss without a file gives Unreadable: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: not found without file)
- A module path without a file gives Unreadable: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: found without file)
- A Python module keeps its dotted path: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: found Python module)
- Omitted Python crate and parent fields yield None: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: found Python module)
- A Rust root retains its file, hash and language: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: found lib.rs)
- The root path is crate and the crate name is fixture: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: found lib.rs)
- A null root parent becomes None: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: found lib.rs)
- An absent files key yields no files list: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: found lib.rs)
- The module answer retains the per-file path, hash and false stale flag: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: found, with files)
- A nested module keeps its qualified path: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: found deep leaf)
- A nested module keeps its parent file: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: found deep leaf)
- Null module path and crate still yield Found: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: found, module path and crate null)
- The binary has neither a module path nor a crate name: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: found, module path and crate null)
- A module miss with null hash yields NotFound without a hash: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: not found, hash null)
- The miss retains the file, language and explanation: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: not found, hash null)
- A language mismatch keeps the requested language and reason: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: not found, indexed as another language)
- The mismatch retains the file hash: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: not found, indexed as another language)
- Unsupported keeps the module language refusal reason: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: unsupported)
- Truncated module JSON gives Unreadable: `src/parse/parse_module_path_tests.rs::parse_module_path_rows` (row: malformed)

## parse_parse_check

- A true parses flag yields Parses: `src/parse/parse_parse_check_tests.rs::parse_parse_check_rows` (row: parses)
- Extra index fields do not change Parses: `src/parse/parse_parse_check_tests.rs::parse_parse_check_rows` (row: parses with unknown keys)
- A failed parse keeps both diagnostics in order: `src/parse/parse_parse_check_tests.rs::parse_parse_check_rows` (row: errors)
- Diagnostics keep their line numbers and columns including column zero: `src/parse/parse_parse_check_tests.rs::parse_parse_check_rows` (row: errors)
- Diagnostics keep their messages: `src/parse/parse_parse_check_tests.rs::parse_parse_check_rows` (row: errors)
- A failed parse without errors yields an empty diagnostic list: `src/parse/parse_parse_check_tests.rs::parse_parse_check_rows` (row: errors key absent)
- Unsupported takes precedence over empty errors and retains the reason: `src/parse/parse_parse_check_tests.rs::parse_parse_check_rows` (row: unsupported)
- A missing parses flag gives Unreadable: `src/parse/parse_parse_check_tests.rs::parse_parse_check_rows` (row: parses missing)
- Truncated parse-check JSON gives Unreadable: `src/parse/parse_parse_check_tests.rs::parse_parse_check_rows` (row: malformed)

## parse_symbol

- Found keeps the symbol id, name, kind and file: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: found)
- Found keeps the line and byte ranges: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: found)
- Found keeps the hash: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: found)
- Found keeps the source text: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: found)
- Extra keys and unrelated stale files do not change Found: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: unknown keys ignored)
- Ambiguous keeps both candidates in file order: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: ambiguous)
- Candidates retain distinct symbol ids and file paths: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: ambiguous)
- Candidates keep their line and byte ranges including byte zero: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: ambiguous)
- Candidates retain the file hash without requiring source: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: ambiguous)
- NotFound keeps the message despite empty candidates: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: not found)
- A stale hash suffices for Stale and is retained: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: stale)
- Stale takes precedence over incomplete candidates without requiring lines: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: stale with extra keys and no lines)
- A stale symbol without a hash gives Unreadable: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: stale without hash)
- not_indexed true gives NotIndexed with the id, file and hash: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: not indexed true)
- A not_indexed string gives NotIndexed with the id, file and hash despite indexState: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: not indexed string)
- not_indexed false leaves a complete symbol Found: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: not indexed false)
- A not_indexed answer without a hash gives Unreadable: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: not indexed without hash)
- A not_indexed answer without an id gives Unreadable: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: not indexed without id)
- A not_indexed answer without a file gives Unreadable: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: not indexed without file)
- An otherwise complete symbol without source gives Unreadable: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: found missing source)
- Truncated symbol JSON gives Unreadable: `src/parse/parse_symbol_tests.rs::parse_symbol_rows` (row: malformed)

## parse_symbols_in

- Found retains the file and hash: `src/parse/parse_symbols_in_tests.rs::parse_symbols_in_rows` (row: found)
- The function and struct keep their ids, names, kinds and order: `src/parse/parse_symbols_in_tests.rs::parse_symbols_in_rows` (row: found)
- A single-line function retains byte zero as its start: `src/parse/parse_symbols_in_tests.rs::parse_symbols_in_rows` (row: found)
- A multiline struct keeps both line and byte ranges: `src/parse/parse_symbols_in_tests.rs::parse_symbols_in_rows` (row: found)
- Extra fields and unrelated stale files do not change the symbol list: `src/parse/parse_symbols_in_tests.rs::parse_symbols_in_rows` (row: unknown keys ignored)
- NotFound retains its message without a file or hash: `src/parse/parse_symbols_in_tests.rs::parse_symbols_in_rows` (row: not found without file and hash)
- A stale hash alone yields Stale with that hash: `src/parse/parse_symbols_in_tests.rs::parse_symbols_in_rows` (row: stale)
- Stale takes precedence over incomplete symbol entries: `src/parse/parse_symbols_in_tests.rs::parse_symbols_in_rows` (row: stale with extra keys and no lines)
- A stale file without a hash gives Unreadable: `src/parse/parse_symbols_in_tests.rs::parse_symbols_in_rows` (row: stale without hash)
- A symbol list without a file hash gives Unreadable: `src/parse/parse_symbols_in_tests.rs::parse_symbols_in_rows` (row: found missing hash)
- Truncated symbols JSON gives Unreadable: `src/parse/parse_symbols_in_tests.rs::parse_symbols_in_rows` (row: malformed)

## ReasonKind::from

- not-indexed decodes to NotIndexed: `src/parse/reason_kind_from_string_tests.rs::reason_kind_rows` (row: not-indexed)
- unresolved decodes to Unresolved: `src/parse/reason_kind_from_string_tests.rs::reason_kind_rows` (row: unresolved)
- name-only decodes to NameOnly: `src/parse/reason_kind_from_string_tests.rs::reason_kind_rows` (row: name-only)
- dynamic decodes to Dynamic: `src/parse/reason_kind_from_string_tests.rs::reason_kind_rows` (row: dynamic)
- stale decodes to Stale: `src/parse/reason_kind_from_string_tests.rs::reason_kind_rows` (row: stale)
- An unknown reason survives as Other with its original text: `src/parse/reason_kind_from_string_tests.rs::reason_kind_rows` (row: cut-short)
- Capitalized Stale stays Other with its case intact: `src/parse/reason_kind_from_string_tests.rs::reason_kind_rows` (row: Stale)

## RefusalReason::from

- defer maps to Defer: `src/parse/refusal_reason_from_tests.rs::refusal_reason_from_rows` (row: defer)
- spawn maps to Spawn: `src/parse/refusal_reason_from_tests.rs::refusal_reason_from_rows` (row: spawn)
- captures maps to Captures: `src/parse/refusal_reason_from_tests.rs::refusal_reason_from_rows` (row: captures)
- multi-return maps to MultiReturn: `src/parse/refusal_reason_from_tests.rs::refusal_reason_from_rows` (row: multi-return)
- side-effect-arg maps to SideEffectArg: `src/parse/refusal_reason_from_tests.rs::refusal_reason_from_rows` (row: side-effect-arg)
- not-single-statement maps to NotSingleStatement: `src/parse/refusal_reason_from_tests.rs::refusal_reason_from_rows` (row: not-single-statement)
- An unknown refusal survives as Other with its original text: `src/parse/refusal_reason_from_tests.rs::refusal_reason_from_rows` (row: recursive)
- Capitalized Defer stays Other with its case intact: `src/parse/refusal_reason_from_tests.rs::refusal_reason_from_rows` (row: Defer)

## symbol_with

- Calls symbol once for repo with check: `src/process/symbol_with_tests.rs::symbol_with_rows` (row: reply)
- Supplies no stdin: `src/process/symbol_with_tests.rs::symbol_with_rows` (row: reply)
- Passes the runner reply unchanged to the parser: `src/process/symbol_with_tests.rs::symbol_with_rows` (row: reply)
- Returns the parsed value rather than the raw reply: `src/process/symbol_with_tests.rs::symbol_with_rows` (row: reply)
- Does not retry symbol when unavailable: `src/process/symbol_with_tests.rs::symbol_with_rows` (row: NotAvailable)
- Skips parsing when the runner fails: `src/process/symbol_with_tests.rs::symbol_with_rows` (row: NotAvailable)
- Propagates NotAvailable: `src/process/symbol_with_tests.rs::symbol_with_rows` (row: NotAvailable)

## symbols_in_with

- Calls symbols-in once for repo with src/lib.rs: `src/process/symbols_in_with_tests.rs::symbols_in_with_rows` (row: reply)
- Supplies no stdin: `src/process/symbols_in_with_tests.rs::symbols_in_with_rows` (row: reply)
- Passes the runner reply unchanged to the parser: `src/process/symbols_in_with_tests.rs::symbols_in_with_rows` (row: reply)
- Returns the parsed value rather than the raw reply: `src/process/symbols_in_with_tests.rs::symbols_in_with_rows` (row: reply)
- Does not retry symbols-in when unavailable: `src/process/symbols_in_with_tests.rs::symbols_in_with_rows` (row: NotAvailable)
- Skips parsing when the runner fails: `src/process/symbols_in_with_tests.rs::symbols_in_with_rows` (row: NotAvailable)
- Propagates NotAvailable: `src/process/symbols_in_with_tests.rs::symbols_in_with_rows` (row: NotAvailable)

## parse_check_with

- Calls parse-check once for repo with a.rs: `src/process/parse_check_with_tests.rs::parse_check_with_rows` (row: reply)
- Sends the bytes `fn f(` on stdin: `src/process/parse_check_with_tests.rs::parse_check_with_rows` (row: reply)
- Passes the runner reply unchanged to the parser: `src/process/parse_check_with_tests.rs::parse_check_with_rows` (row: reply)
- Returns the parsed value rather than the raw reply: `src/process/parse_check_with_tests.rs::parse_check_with_rows` (row: reply)
- Does not retry parse-check when unavailable: `src/process/parse_check_with_tests.rs::parse_check_with_rows` (row: NotAvailable)
- Skips parsing when the runner fails: `src/process/parse_check_with_tests.rs::parse_check_with_rows` (row: NotAvailable)
- Propagates NotAvailable: `src/process/parse_check_with_tests.rs::parse_check_with_rows` (row: NotAvailable)

## changed_with

- Calls changed once for repo with src/a.rs then src/b.rs: `src/process/changed_with_tests.rs::changed_with_rows` (row: reply)
- Supplies no stdin: `src/process/changed_with_tests.rs::changed_with_rows` (row: reply)
- Passes the runner reply unchanged to the parser: `src/process/changed_with_tests.rs::changed_with_rows` (row: reply)
- Returns the parsed value rather than the raw reply: `src/process/changed_with_tests.rs::changed_with_rows` (row: reply)
- Does not retry changed when unavailable: `src/process/changed_with_tests.rs::changed_with_rows` (row: NotAvailable)
- Skips parsing when the runner fails: `src/process/changed_with_tests.rs::changed_with_rows` (row: NotAvailable)
- Propagates NotAvailable: `src/process/changed_with_tests.rs::changed_with_rows` (row: NotAvailable)

## references_with

- Calls references once for repo with helper: `src/process/references_with_tests.rs::references_with_rows` (row: reply)
- Supplies no stdin: `src/process/references_with_tests.rs::references_with_rows` (row: reply)
- Passes the runner reply unchanged to the parser: `src/process/references_with_tests.rs::references_with_rows` (row: reply)
- Returns the parsed value rather than the raw reply: `src/process/references_with_tests.rs::references_with_rows` (row: reply)
- Does not retry references when unavailable: `src/process/references_with_tests.rs::references_with_rows` (row: NotAvailable)
- Skips parsing when the runner fails: `src/process/references_with_tests.rs::references_with_rows` (row: NotAvailable)
- Propagates NotAvailable: `src/process/references_with_tests.rs::references_with_rows` (row: NotAvailable)

## reachable_with

- Calls reachable once for repo with helper: `src/process/reachable_with_tests.rs::reachable_with_rows` (row: reply)
- Supplies no stdin: `src/process/reachable_with_tests.rs::reachable_with_rows` (row: reply)
- Passes the runner reply unchanged to the parser: `src/process/reachable_with_tests.rs::reachable_with_rows` (row: reply)
- Returns the parsed value rather than the raw reply: `src/process/reachable_with_tests.rs::reachable_with_rows` (row: reply)
- Does not retry reachable when unavailable: `src/process/reachable_with_tests.rs::reachable_with_rows` (row: NotAvailable)
- Skips parsing when the runner fails: `src/process/reachable_with_tests.rs::reachable_with_rows` (row: NotAvailable)
- Propagates NotAvailable: `src/process/reachable_with_tests.rs::reachable_with_rows` (row: NotAvailable)

## orphaned_by_with

- Calls orphaned-by once for repo with caller then other: `src/process/orphaned_by_with_tests.rs::orphaned_by_with_rows` (row: reply)
- Supplies no stdin: `src/process/orphaned_by_with_tests.rs::orphaned_by_with_rows` (row: reply)
- Passes the runner reply unchanged to the parser: `src/process/orphaned_by_with_tests.rs::orphaned_by_with_rows` (row: reply)
- Returns the parsed value rather than the raw reply: `src/process/orphaned_by_with_tests.rs::orphaned_by_with_rows` (row: reply)
- Does not retry orphaned-by when unavailable: `src/process/orphaned_by_with_tests.rs::orphaned_by_with_rows` (row: NotAvailable)
- Skips parsing when the runner fails: `src/process/orphaned_by_with_tests.rs::orphaned_by_with_rows` (row: NotAvailable)
- Propagates NotAvailable: `src/process/orphaned_by_with_tests.rs::orphaned_by_with_rows` (row: NotAvailable)

## module_path_with

- Calls module-path once for repo with src/lib.rs then rust: `src/process/module_path_with_tests.rs::module_path_with_rows` (row: reply)
- Supplies no stdin: `src/process/module_path_with_tests.rs::module_path_with_rows` (row: reply)
- Passes the runner reply unchanged to the parser: `src/process/module_path_with_tests.rs::module_path_with_rows` (row: reply)
- Returns the parsed value rather than the raw reply: `src/process/module_path_with_tests.rs::module_path_with_rows` (row: reply)
- Does not retry module-path when unavailable: `src/process/module_path_with_tests.rs::module_path_with_rows` (row: NotAvailable)
- Skips parsing when the runner fails: `src/process/module_path_with_tests.rs::module_path_with_rows` (row: NotAvailable)
- Propagates NotAvailable: `src/process/module_path_with_tests.rs::module_path_with_rows` (row: NotAvailable)

## imports_with

- Calls imports once for repo with src/lib.rs: `src/process/imports_with_tests.rs::imports_with_rows` (row: reply)
- Supplies no stdin: `src/process/imports_with_tests.rs::imports_with_rows` (row: reply)
- Passes the runner reply unchanged to the parser: `src/process/imports_with_tests.rs::imports_with_rows` (row: reply)
- Returns the parsed value rather than the raw reply: `src/process/imports_with_tests.rs::imports_with_rows` (row: reply)
- Does not retry imports when unavailable: `src/process/imports_with_tests.rs::imports_with_rows` (row: NotAvailable)
- Skips parsing when the runner fails: `src/process/imports_with_tests.rs::imports_with_rows` (row: NotAvailable)
- Propagates NotAvailable: `src/process/imports_with_tests.rs::imports_with_rows` (row: NotAvailable)

## inline_check_with

- Calls inline-check once for repo with Thing: `src/process/inline_check_with_tests.rs::inline_check_with_rows` (row: reply)
- Supplies no stdin: `src/process/inline_check_with_tests.rs::inline_check_with_rows` (row: reply)
- Passes the runner reply unchanged to the parser: `src/process/inline_check_with_tests.rs::inline_check_with_rows` (row: reply)
- Returns the parsed value rather than the raw reply: `src/process/inline_check_with_tests.rs::inline_check_with_rows` (row: reply)
- Does not retry inline-check when unavailable: `src/process/inline_check_with_tests.rs::inline_check_with_rows` (row: NotAvailable)
- Skips parsing when the runner fails: `src/process/inline_check_with_tests.rs::inline_check_with_rows` (row: NotAvailable)
- Propagates NotAvailable: `src/process/inline_check_with_tests.rs::inline_check_with_rows` (row: NotAvailable)

## candidate_names

- Non-Windows lookup uses only bare ccting despite PATHEXT: `src/process/candidate_names_tests.rs::candidate_names_rows` (row: windows false, PATHEXT .EXE)
- Windows without PATHEXT tries only ccting.exe: `src/process/candidate_names_tests.rs::candidate_names_rows` (row: windows true, PATHEXT unset)
- Windows tries ccting.exe first: `src/process/candidate_names_tests.rs::candidate_names_rows` (row: .COM;.EXE;.BAT)
- An uppercase EXE entry does not duplicate the executable: `src/process/candidate_names_tests.rs::candidate_names_rows` (row: .COM;.EXE;.BAT)
- Other extensions retain their case and order: `src/process/candidate_names_tests.rs::candidate_names_rows` (row: .COM;.EXE;.BAT)
- Empty extension entries produce no names: `src/process/candidate_names_tests.rs::candidate_names_rows` (row: ;.cmd;)
- Windows includes ccting.exe before ccting.cmd even without an EXE entry: `src/process/candidate_names_tests.rs::candidate_names_rows` (row: ;.cmd;)

## ccting_args

- Without operands the arguments are changed, --path, /tmp/repo and --json in order: `src/process/ccting_args_tests.rs::ccting_args_rows` (row: [])
- Two path operands follow --json separately in their original order: `src/process/ccting_args_tests.rs::ccting_args_rows` (row: src/a.rs)

## ccting_command

- Preserves the program path /bin/ccting: `src/process/ccting_command_tests.rs::ccting_command_rows` (row: /bin/ccting)
- Preserves the complete symbol argument list in order: `src/process/ccting_command_tests.rs::ccting_command_rows` (row: /bin/ccting)
- Leaves the working directory unset for /bin/ccting: `src/process/ccting_command_tests.rs::ccting_command_rows` (row: /bin/ccting)
- Preserves the program path tools/ccting: `src/process/ccting_command_tests.rs::ccting_command_rows` (row: tools/ccting)
- Preserves the complete parse-check argument list in order: `src/process/ccting_command_tests.rs::ccting_command_rows` (row: tools/ccting)
- Leaves the working directory unset for tools/ccting: `src/process/ccting_command_tests.rs::ccting_command_rows` (row: tools/ccting)

## find_on_path

- No matching file in the listed directory gives None: `src/process/find_on_path_tests.rs::find_on_path_rows` (row: not found)
- Search continues past a directory without a match: `src/process/find_on_path_tests.rs::find_on_path_rows` (row: found in the second dir)
- The first directory containing the name wins: `src/process/find_on_path_tests.rs::find_on_path_rows` (row: first dir wins)
- The first matching name wins within a directory: `src/process/find_on_path_tests.rs::find_on_path_rows` (row: earlier name wins in one dir)
- An empty PATH does not select a local ccting: `src/process/find_on_path_tests.rs::find_on_path_rows` (row: empty path)
- An empty leading entry is skipped in favor of the next directory: `src/process/find_on_path_tests.rs::find_on_path_rows` (row: skip empty entry)
- A later candidate in the first directory beats the first candidate in the next directory: `src/process/find_on_path_tests.rs::find_on_path_rows` (row: second name before next dir)

## locate_ccting

- Missing PATH gives None: `src/process/locate_ccting_tests.rs::locate_ccting_rows` (row: PATH unset, file ccting)
- Non-Windows lookup finds the bare executable in the second directory: `src/process/locate_ccting_tests.rs::locate_ccting_rows` (row: PATH a:b, file b/ccting)
- Non-Windows lookup ignores the CMD extension in PATHEXT: `src/process/locate_ccting_tests.rs::locate_ccting_rows` (row: PATH a:b, file b/ccting.CMD (non-Windows))
- Windows finds the executable even with only CMD in PATHEXT: `src/process/locate_ccting_tests.rs::locate_ccting_rows` (row: PATH a;b, file b/ccting.exe)
- Windows falls back to the CMD extension from PATHEXT: `src/process/locate_ccting_tests.rs::locate_ccting_rows` (row: PATH a;b, file b/ccting.CMD (Windows))

## read_output

- Exit zero returns the UTF-8 stdout unchanged: `src/process/read_output_tests.rs::read_output_rows` (row: accepted)
- Invalid UTF-8 on successful exit gives Unreadable: `src/process/read_output_tests.rs::read_output_rows` (row: exit 0, stdout bytes ff fe)
- The detail identifies a one-byte invalid sequence at offset zero: `src/process/read_output_tests.rs::read_output_rows` (row: exit 0, stdout bytes ff fe)
- Exit one gives Failed with code 1 despite stdout: `src/process/read_output_tests.rs::read_output_rows` (row: Some(1))
- Failure retains stderr including its trailing newline: `src/process/read_output_tests.rs::read_output_rows` (row: Some(1))
- An absent exit code gives Failed with no code: `src/process/read_output_tests.rs::read_output_rows` (row: None)
- Invalid stderr bytes become replacement characters: `src/process/read_output_tests.rs::read_output_rows` (row: None)

## retry_in_use

- The ok case makes exactly 1 removal attempt: `src/process/retry_in_use_tests.rs::retry_in_use_rows` (row: ok)
- The ok case does not wait: `src/process/retry_in_use_tests.rs::retry_in_use_rows` (row: ok)
- The ok case returns success: `src/process/retry_in_use_tests.rs::retry_in_use_rows` (row: ok)
- The released case makes exactly 3 removal attempts: `src/process/retry_in_use_tests.rs::retry_in_use_rows` (row: released)
- The released case waits 200 ms in 100 ms steps: `src/process/retry_in_use_tests.rs::retry_in_use_rows` (row: released)
- The released case returns success: `src/process/retry_in_use_tests.rs::retry_in_use_rows` (row: released)
- The other case makes exactly 1 removal attempt: `src/process/retry_in_use_tests.rs::retry_in_use_rows` (row: other)
- The other case does not wait: `src/process/retry_in_use_tests.rs::retry_in_use_rows` (row: other)
- The other case returns error 2: `src/process/retry_in_use_tests.rs::retry_in_use_rows` (row: other)
- The always busy case makes exactly 51 removal attempts: `src/process/retry_in_use_tests.rs::retry_in_use_rows` (row: always busy)
- The always busy case waits 5000 ms in 100 ms steps: `src/process/retry_in_use_tests.rs::retry_in_use_rows` (row: always busy)
- The always busy case returns error 32: `src/process/retry_in_use_tests.rs::retry_in_use_rows` (row: always busy)

## run_ccting

- A repository that cannot be canonicalized gives NotAvailable: `src/process/run_ccting_tests.rs::run_ccting_rows` (row: canonicalize)
- A canonical path that is not a directory gives NotAvailable: `src/process/run_ccting_tests.rs::run_ccting_rows` (row: file)
- An absent executable gives NotAvailable: `src/process/run_ccting_tests.rs::run_ccting_rows` (row: not on path)
- An Unreadable spawn error retains the pipe detail: `src/process/run_ccting_tests.rs::run_ccting_rows` (row: spawn)
- Exit 2 gives Failed with code 2 and stderr bad even with valid stdout: `src/process/run_ccting_tests.rs::run_ccting_rows` (row: exit)
- An index rooted at /other gives OutsideRepo naming /other: `src/process/run_ccting_tests.rs::run_ccting_rows` (row: index)
- A matching canonical index root returns the original text: `src/process/run_ccting_tests.rs::run_ccting_rows` (row: good)
- An empty JSON object passes through unchanged: `src/process/run_ccting_tests.rs::run_ccting_rows` (row: arguments)
- Spawns the platform executable in bin exactly once: `src/process/run_ccting_tests.rs::run_ccting_rows` (row: arguments)
- Passes parse-check, --path, the original repo spelling, --json and a.rs in order: `src/process/run_ccting_tests.rs::run_ccting_rows` (row: arguments)
- Forwards the exact source bytes on stdin: `src/process/run_ccting_tests.rs::run_ccting_rows` (row: arguments)

## spawn_error

- A NotFound spawn error gives NotAvailable: `src/process/spawn_error_tests.rs::spawn_error_rows` (row: NotFound)
- A PermissionDenied spawn error gives NotAvailable: `src/process/spawn_error_tests.rs::spawn_error_rows` (row: PermissionDenied)
- A Other spawn error gives NotAvailable: `src/process/spawn_error_tests.rs::spawn_error_rows` (row: Other)

## wait_error

- A broken pipe while waiting gives Unreadable: `src/process/wait_error_tests.rs::wait_error_rows` (row: broken pipe)
- The detail identifies output collection and retains the broken pipe cause: `src/process/wait_error_tests.rs::wait_error_rows` (row: broken pipe)

## teardown_with

- With no marker, skips stop: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: empty)
- With no marker, attempts removal: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: empty)
- When server.pid clears despite a stop error, calls stop: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: cleared)
- When server.pid clears despite a stop error, attempts removal: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: cleared)
- When builder.pid remains, calls stop: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: kept)
- When builder.pid remains, skips removal: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: kept)
- When removal fails after server.pid clears, calls stop: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: remove fails)
- When removal fails after server.pid clears, attempts removal: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: remove fails)

## TeardownReport

- With no marker, has no stop result: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: empty)
- With no marker, lists no remaining markers: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: empty)
- With no marker, removed reports success: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: empty)
- When server.pid clears despite a stop error, includes a stop result: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: cleared)
- When server.pid clears despite a stop error, lists no remaining markers: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: cleared)
- When server.pid clears despite a stop error, removed reports success: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: cleared)
- When builder.pid remains, includes a stop result: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: kept)
- When builder.pid remains, lists only builder.pid: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: kept)
- When builder.pid remains, removed reports success: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: kept)
- When removal fails after server.pid clears, includes a stop result: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: remove fails)
- When removal fails after server.pid clears, lists no remaining markers: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: remove fails)
- When removal fails after server.pid clears, removed reports the stub remove error: `src/process/teardown_with_tests.rs::teardown_with_rows` (row: remove fails)

## symbol

- A unique name gives Found with name unique_one: `tests/part_a.rs::part_a_real_ccting`
- The found kind is function: `tests/part_a.rs::part_a_real_ccting`
- The found file is src/lib.rs: `tests/part_a.rs::part_a_real_ccting`
- The start line does not exceed the end line: `tests/part_a.rs::part_a_real_ccting`
- The byte range is nonempty and increasing: `tests/part_a.rs::part_a_real_ccting`
- The found symbol carries a 64-character lowercase hexadecimal hash: `tests/part_a.rs::part_a_real_ccting`
- The source includes the original unique_one definition: `tests/part_a.rs::part_a_real_ccting`
- A repeated name gives Ambiguous with two candidates: `tests/part_a.rs::part_a_real_ccting`
- An absent name gives NotFound: `tests/part_a.rs::part_a_real_ccting`
- A relative repository finds unique_one in src/lib.rs: `tests/part_a.rs::part_a_real_ccting` (row: relative repository)
- A missing repository gives NotAvailable: `tests/part_a.rs::part_a_real_ccting` (row: missing repository)
- A child directory rejects the parent index with OutsideRepo: `tests/part_a.rs::part_a_real_ccting` (row: child symbol walk-up)
- The rejected index matches the canonical parent path after path normalization: `tests/part_a.rs::part_a_real_ccting` (row: child symbol walk-up)

## changed

- A child directory rejects the parent index with OutsideRepo: `tests/part_a.rs::part_a_real_ccting` (row: child changed walk-up)
- The rejected index matches the canonical parent path after path normalization: `tests/part_a.rs::part_a_real_ccting` (row: child changed walk-up)
- The accepted paths include the rewritten src/lib.rs: `tests/part_a.rs::part_a_real_ccting`

## symbols_in

- An indexed file gives Found naming src/lib.rs: `tests/part_a.rs::part_a_real_ccting`
- The file carries a 64-character lowercase hexadecimal hash: `tests/part_a.rs::part_a_real_ccting`
- The list includes unique_one: `tests/part_a.rs::part_a_real_ccting`
- The list includes repeated: `tests/part_a.rs::part_a_real_ccting`
- A missing file gives NotFound: `tests/part_a.rs::part_a_real_ccting`

## parse_check

- Valid replacement Rust gives Parses: `tests/part_a.rs::part_a_real_ccting`
- Broken Rust gives a nonempty Errors list: `tests/part_a.rs::part_a_real_ccting`
- Every reported error line is at least one: `tests/part_a.rs::part_a_real_ccting`
- The missing expression produces an error at line 2 column 10: `tests/part_a.rs::part_a_real_ccting` (row: syntax position)

## references

- The answer identifies src/lib.rs::helper: `tests/part_b.rs::references_real_ccting`
- The src/lib.rs file entry is not stale: `tests/part_b.rs::references_real_ccting`
- The src/lib.rs entry carries a 64-character lowercase hexadecimal hash: `tests/part_b.rs::references_real_ccting`
- A verified definition occurs in src/lib.rs on line 4: `tests/part_b.rs::references_real_ccting` (row: Definition)
- A verified use occurs in src/lib.rs on line 6: `tests/part_b.rs::references_real_ccting` (row: Use)
- A TestName occurs in src/lib.rs on line 11: `tests/part_b.rs::references_real_ccting`
- An absent name gives NotFound: `tests/part_b.rs::references_real_ccting`

## reachable

- The answer identifies src/lib.rs::helper: `tests/part_b.rs::reachable_real_ccting`
- The src/lib.rs file entry is not stale: `tests/part_b.rs::reachable_real_ccting`
- The src/lib.rs entry carries a 64-character lowercase hexadecimal hash: `tests/part_b.rs::reachable_real_ccting`
- The helper is reached: `tests/part_b.rs::reachable_real_ccting`
- The helper is not reached from outside: `tests/part_b.rs::reachable_real_ccting`
- The duplicate name gives Ambiguous with two candidates: `tests/part_b.rs::reachable_real_ccting`
- The duplicate candidates include duplicate in src/lib.rs: `tests/part_b.rs::reachable_real_ccting` (row: src/lib.rs)
- The duplicate candidates include duplicate in src/other.rs: `tests/part_b.rs::reachable_real_ccting` (row: src/other.rs)
- The callers include src/lib.rs::invokes_helper as a call in src/lib.rs on line 6: `tests/part_b.rs::reachable_real_ccting` (row: Call)
- The callers include src/lib.rs::helper_works as a test in src/lib.rs on line 12: `tests/part_b.rs::reachable_real_ccting` (row: Test)

## orphaned_by

- The answer names only src/lib.rs::caller as input: `tests/part_b.rs::orphaned_by_real_ccting`
- The src/lib.rs file entry is not stale: `tests/part_b.rs::orphaned_by_real_ccting`
- The src/lib.rs entry carries a 64-character lowercase hexadecimal hash: `tests/part_b.rs::orphaned_by_real_ccting`
- Removing caller orphans src/lib.rs::leaf: `tests/part_b.rs::orphaned_by_real_ccting`
- The orphan is a function named leaf: `tests/part_b.rs::orphaned_by_real_ccting`
- Its range starts and ends on line 2 of src/lib.rs: `tests/part_b.rs::orphaned_by_real_ccting`

## module_path

- Found identifies src/lib.rs: `tests/part_c.rs::module_path_real_ccting` (row: src/lib.rs)
- The language is rust: `tests/part_c.rs::module_path_real_ccting` (row: src/lib.rs)
- The module path is crate: `tests/part_c.rs::module_path_real_ccting` (row: src/lib.rs)
- The crate name is fixture: `tests/part_c.rs::module_path_real_ccting` (row: src/lib.rs)
- No parent is present: `tests/part_c.rs::module_path_real_ccting` (row: src/lib.rs)
- The file carries a 64-character lowercase hexadecimal hash: `tests/part_c.rs::module_path_real_ccting` (row: src/lib.rs)
- Found identifies src/deep/leaf.rs: `tests/part_c.rs::module_path_real_ccting` (row: src/deep/leaf.rs)
- The language is rust: `tests/part_c.rs::module_path_real_ccting` (row: src/deep/leaf.rs)
- The module path is crate::deep::leaf: `tests/part_c.rs::module_path_real_ccting` (row: src/deep/leaf.rs)
- The crate name is fixture: `tests/part_c.rs::module_path_real_ccting` (row: src/deep/leaf.rs)
- The parent is src/deep.rs: `tests/part_c.rs::module_path_real_ccting` (row: src/deep/leaf.rs)
- The file carries a 64-character lowercase hexadecimal hash: `tests/part_c.rs::module_path_real_ccting` (row: src/deep/leaf.rs)
- Found identifies pkg/mod.py: `tests/part_c.rs::module_path_real_ccting` (row: pkg/mod.py)
- The language is python: `tests/part_c.rs::module_path_real_ccting` (row: pkg/mod.py)
- The module path is pkg.mod: `tests/part_c.rs::module_path_real_ccting` (row: pkg/mod.py)
- No crate name is present: `tests/part_c.rs::module_path_real_ccting` (row: pkg/mod.py)
- No parent is present: `tests/part_c.rs::module_path_real_ccting` (row: pkg/mod.py)
- The file carries a 64-character lowercase hexadecimal hash: `tests/part_c.rs::module_path_real_ccting` (row: pkg/mod.py)
- Missing nope.rs gives NotFound naming nope.rs: `tests/part_c.rs::module_path_real_ccting`
- The missing file retains language rust: `tests/part_c.rs::module_path_real_ccting`
- The missing file has no hash: `tests/part_c.rs::module_path_real_ccting`
- Requesting go for pkg/mod.py gives Unsupported: `tests/part_c.rs::module_path_real_ccting`

## imports

- Found identifies src/lib.rs: `tests/part_c.rs::imports_real_ccting` (row: src/lib.rs)
- src/lib.rs carries a 64-character lowercase hexadecimal hash: `tests/part_c.rs::imports_real_ccting` (row: src/lib.rs)
- src/lib.rs has no not-indexed flag: `tests/part_c.rs::imports_real_ccting` (row: src/lib.rs)
- src/lib.rs has exactly 2 imports: `tests/part_c.rs::imports_real_ccting` (row: src/lib.rs)
- Found identifies pkg/mod.py: `tests/part_c.rs::imports_real_ccting` (row: pkg/mod.py)
- pkg/mod.py carries a 64-character lowercase hexadecimal hash: `tests/part_c.rs::imports_real_ccting` (row: pkg/mod.py)
- pkg/mod.py has no not-indexed flag: `tests/part_c.rs::imports_real_ccting` (row: pkg/mod.py)
- pkg/mod.py has exactly 3 imports: `tests/part_c.rs::imports_real_ccting` (row: pkg/mod.py)
- Found identifies Cargo.toml: `tests/part_c.rs::imports_real_ccting`
- Cargo.toml carries a 64-character lowercase hexadecimal hash: `tests/part_c.rs::imports_real_ccting`
- Cargo.toml has a not-indexed marker: `tests/part_c.rs::imports_real_ccting`
- Cargo.toml has exactly 0 imports: `tests/part_c.rs::imports_real_ccting`
- Import 1 preserves the exact text of the grouped std::collections use with alias E on line 1: `tests/part_c.rs::imports_real_ccting` (row: src/lib.rs)
- Import 1 lists HashMap and hash_map::Entry as E: `tests/part_c.rs::imports_real_ccting` (row: src/lib.rs)
- Import 1 has its from field set to std::collections: `tests/part_c.rs::imports_real_ccting` (row: src/lib.rs)
- Import 2 preserves the exact text of use regex; on line 2: `tests/part_c.rs::imports_real_ccting` (row: src/lib.rs)
- Import 2 lists regex: `tests/part_c.rs::imports_real_ccting` (row: src/lib.rs)
- Import 2 has its from field set to an empty string: `tests/part_c.rs::imports_real_ccting` (row: src/lib.rs)
- Import 1 preserves the exact text of import os.path, sys as system on line 1: `tests/part_c.rs::imports_real_ccting` (row: pkg/mod.py)
- Import 1 lists os.path and sys as system: `tests/part_c.rs::imports_real_ccting` (row: pkg/mod.py)
- Import 1 has its from field absent: `tests/part_c.rs::imports_real_ccting` (row: pkg/mod.py)
- Import 2 preserves the exact text of from . import x on line 2: `tests/part_c.rs::imports_real_ccting` (row: pkg/mod.py)
- Import 2 lists x: `tests/part_c.rs::imports_real_ccting` (row: pkg/mod.py)
- Import 2 has its from field set to a single dot: `tests/part_c.rs::imports_real_ccting` (row: pkg/mod.py)
- Import 3 preserves the exact text of the parenthesized os import including newlines and indentation on line 3: `tests/part_c.rs::imports_real_ccting` (row: pkg/mod.py)
- Import 3 lists path and sep: `tests/part_c.rs::imports_real_ccting` (row: pkg/mod.py)
- Import 3 has its from field set to os: `tests/part_c.rs::imports_real_ccting` (row: pkg/mod.py)
- The Go file main.go gives Unsupported: `tests/part_c.rs::imports_real_ccting`

## inline_check

- The checked answer identifies src/lib.rs::plus_one: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::plus_one)
- plus_one has a non-stale entry for src/lib.rs: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::plus_one)
- plus_one includes a 64-character lowercase hexadecimal hash for src/lib.rs: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::plus_one)
- plus_one is inlinable with body x + 1: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::plus_one)
- The only parameter has name x and text x: i32: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::plus_one)
- plus_one has a verified call in src/lib.rs on line 11 without side effects: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::plus_one)
- The checked answer identifies pkg/mod.py::Box::method: `tests/part_c.rs::inline_check_real_ccting` (row: pkg/mod.py::Box::method)
- Box::method has a non-stale entry for pkg/mod.py: `tests/part_c.rs::inline_check_real_ccting` (row: pkg/mod.py::Box::method)
- Box::method includes a 64-character lowercase hexadecimal hash for pkg/mod.py: `tests/part_c.rs::inline_check_real_ccting` (row: pkg/mod.py::Box::method)
- Box::method is inlinable with body 1: `tests/part_c.rs::inline_check_real_ccting` (row: pkg/mod.py::Box::method)
- The only parameter has name and text self: `tests/part_c.rs::inline_check_real_ccting` (row: pkg/mod.py::Box::method)
- The checked answer identifies src/lib.rs::two: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::two)
- two has a non-stale entry for src/lib.rs: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::two)
- two includes a 64-character lowercase hexadecimal hash for src/lib.rs: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::two)
- two is refused with Defer: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::two)
- The checked answer identifies pkg/mod.py::gen: `tests/part_c.rs::inline_check_real_ccting` (row: pkg/mod.py::gen)
- gen has a non-stale entry for pkg/mod.py: `tests/part_c.rs::inline_check_real_ccting` (row: pkg/mod.py::gen)
- gen includes a 64-character lowercase hexadecimal hash for pkg/mod.py: `tests/part_c.rs::inline_check_real_ccting` (row: pkg/mod.py::gen)
- gen is refused with Defer: `tests/part_c.rs::inline_check_real_ccting` (row: pkg/mod.py::gen)
- The checked answer identifies pkg/mod.py::global_use: `tests/part_c.rs::inline_check_real_ccting` (row: pkg/mod.py::global_use)
- global_use has a non-stale entry for pkg/mod.py: `tests/part_c.rs::inline_check_real_ccting` (row: pkg/mod.py::global_use)
- global_use includes a 64-character lowercase hexadecimal hash for pkg/mod.py: `tests/part_c.rs::inline_check_real_ccting` (row: pkg/mod.py::global_use)
- global_use is refused with Captures: `tests/part_c.rs::inline_check_real_ccting` (row: pkg/mod.py::global_use)
- The checked answer identifies src/lib.rs::spawner: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::spawner)
- spawner has a non-stale entry for src/lib.rs: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::spawner)
- spawner includes a 64-character lowercase hexadecimal hash for src/lib.rs: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::spawner)
- spawner is refused with Spawn: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::spawner)
- The checked answer identifies src/lib.rs::early: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::early)
- early has a non-stale entry for src/lib.rs: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::early)
- early includes a 64-character lowercase hexadecimal hash for src/lib.rs: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::early)
- early is refused with MultiReturn: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::early)
- The checked answer identifies src/lib.rs::effect_target: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::effect_target)
- effect_target has a non-stale entry for src/lib.rs: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::effect_target)
- effect_target includes a 64-character lowercase hexadecimal hash for src/lib.rs: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::effect_target)
- effect_target is refused with SideEffectArg: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::effect_target)
- effect_target has a verified call in src/lib.rs on line 11 with side effects: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::effect_target)
- The checked answer identifies src/lib.rs::sequence: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::sequence)
- sequence has a non-stale entry for src/lib.rs: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::sequence)
- sequence includes a 64-character lowercase hexadecimal hash for src/lib.rs: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::sequence)
- sequence is refused with NotSingleStatement: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::sequence)
- A Rust struct gives Unsupported retaining src/lib.rs::Thing: `tests/part_c.rs::inline_check_real_ccting` (row: src/lib.rs::Thing)
- The Go function gives Unsupported without an ID: `tests/part_c.rs::inline_check_real_ccting` (row: main.go::Hello)
- An absent name gives a checked NotFound: `tests/part_c.rs::inline_check_real_ccting`

## teardown_state_dir

- A lone builder marker produces a successful stop process status: `tests/scratch_state_teardown.rs::teardown_sends_stop_for_lone_builder`
- Stop output includes No Ting server running: `tests/scratch_state_teardown.rs::teardown_sends_stop_for_lone_builder`
- The stub receives daemon --stop: `tests/scratch_state_teardown.rs::drop_with_marker_left_keeps_folder_and_panics_naming_it`
- The child gets the scratch state directory after the parent variable is removed: `tests/scratch_state_teardown.rs::drop_with_marker_left_keeps_folder_and_panics_naming_it`
- A surviving builder.pid remains on disk: `tests/scratch_state_teardown.rs::drop_with_marker_left_keeps_folder_and_panics_naming_it`

## ScratchState::drop

- Dropping state with a surviving marker panics naming the folder, builder.pid and the text read from it (`holds "not-a-pid"`), and the decision to keep the folder: `tests/scratch_state_teardown.rs::drop_with_marker_left_keeps_folder_and_panics_naming_it`

## retry_teardown

- A marker that clears on the second try ends clean after one wait: `tests/scratch_state_teardown.rs::retry_teardown_rows` (row: clears on second try)
- A marker that never clears is still reported after 50 waits of 100 ms: `tests/scratch_state_teardown.rs::retry_teardown_rows` (row: never clears)
- No marker means one teardown and no wait: `tests/scratch_state_teardown.rs::retry_teardown_rows` (row: no marker)

## remove_scratch

- A path other than the one created, one not directly under the scratch root, or a file is refused naming the path, and nothing is removed: `tests/scratch_removal.rs::scratch_removal_refuses_mismatched_paths_and_non_directories`
- A symlink is refused and its target kept (unix): `tests/scratch_removal.rs::scratch_removal_refuses_symlink_without_removing_target`
- A live writer pid is refused as alive and the folder kept: `tests/scratch_removal.rs::scratch_removal_refuses_live_writer`
- Pid 1 for a non-root user is refused quoting kill's `Operation not permitted`, and the folder kept: `tests/scratch_removal.rs::scratch_removal_refuses_live_writer`
- An open `.ccting/index.db` is refused naming `index.db`, and the folder kept (unix): `tests/scratch_removal.rs::scratch_removal_refuses_open_index_file`
- On Windows an open `index.db` refuses the rename: another file in the folder survives and the error says the folder was kept: `tests/scratch_removal.rs::scratch_removal_refuses_open_index_file_on_windows`
- tasklist's answer reads alive only for an exact PID-column match, never a prefix, a longer number or an image name: `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive`
- A tasklist "no tasks" line, localized or not, or empty output reads as dead: `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive`
- A failed tasklist is refused, even when its output lists the pid: `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive`
- On Windows, a deletion that fails after the rename keeps the folder at `<root>/<name>.removing`, and the error says "folder kept" and names it (the failing delete injected through `remove_scratch_with`): `tests/scratch_removal.rs::scratch_removal_keeps_aside_when_delete_fails`
- A folder with no index, or with a dead writer, is removed: `tests/scratch_removal.rs::scratch_removal_removes_without_live_writer`

## bounded_within

- A timed-out worker exits with code 124: `tests/bounded_timeout.rs::timed_out_call_runs_nothing_later`
- Timeout stderr names the call and the 300 ms bound: `tests/bounded_timeout.rs::timed_out_call_runs_nothing_later`
- Timeout stderr names the retained repository path: `tests/bounded_timeout.rs::timed_out_call_runs_nothing_later`
- Worker stdout includes the child start marker: `tests/bounded_timeout.rs::timed_out_call_runs_nothing_later`
- The delayed write leaves no marker file: `tests/bounded_timeout.rs::timed_out_call_runs_nothing_later`

## Totals
Conditions: 623

Tests: 69 (before this order: 68)

Tests deleted (0)

Tests added (1):

- `tests/scratch_removal.rs::scratch_removal_keeps_aside_when_delete_fails`

Tests added earlier today (8):

- `tests/scratch_removal.rs::scratch_removal_refuses_mismatched_paths_and_non_directories`
- `tests/scratch_removal.rs::scratch_removal_refuses_symlink_without_removing_target`
- `tests/scratch_removal.rs::scratch_removal_refuses_live_writer`
- `tests/scratch_removal.rs::scratch_removal_refuses_open_index_file`
- `tests/scratch_removal.rs::scratch_removal_refuses_open_index_file_on_windows`
- `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive`
- `tests/scratch_removal.rs::scratch_removal_removes_without_live_writer`
- `tests/scratch_state_teardown.rs::retry_teardown_rows`

Table rows added (13):

- `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive` (row: exact)
- `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive` (row: prefix_12)
- `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive` (row: prefix_123)
- `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive` (row: longer)
- `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive` (row: info)
- `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive` (row: localized_info)
- `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive` (row: second_line)
- `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive` (row: image_name)
- `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive` (row: empty)
- `tests/scratch_removal.rs::scratch_removal_decides_tasklist_alive` (row: failed_exit)
- `tests/scratch_state_teardown.rs::retry_teardown_rows` (row: clears on second try)
- `tests/scratch_state_teardown.rs::retry_teardown_rows` (row: never clears)
- `tests/scratch_state_teardown.rs::retry_teardown_rows` (row: no marker)
