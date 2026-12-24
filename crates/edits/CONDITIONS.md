# edits: conditions

Each line names a condition a function of the edits crate must meet and the test that checks it.

## plan_resolved_edit_symbol_on

- A folder at the symbol's path gives `Refused` (exit 1), `PathRefused`, with `is a folder`: `src/plan_resolved_edit_symbol_on_tests.rs::plans_resolved_symbol_on_disk` (row: folder)
- A dangling link gives `Refused` (exit 1), `PathRefused`: `src/plan_resolved_edit_symbol_on_tests.rs::plans_resolved_symbol_on_disk` (row: dangling symlink)
- A path outside the zone walls gives `Refused`, `PathRefused`: `src/plan_resolved_edit_symbol_on_tests.rs::plans_resolved_symbol_on_disk` (row: outside walls)
- A link out of the repository root gives `Refused`, `PathRefused`: `src/plan_resolved_edit_symbol_on_tests.rs::plans_resolved_symbol_on_disk` (row: outside root)
- Ting's hash behind the disk gives `Stale`, `IndexBehind`: `src/plan_resolved_edit_symbol_on_tests.rs::plans_resolved_symbol_on_disk` (row: stale)
- A refusal runs no parse check, writes nothing and never tells Ting of a change: `src/plan_resolved_edit_symbol_on_tests.rs::plans_resolved_symbol_on_disk` (row: every refusal row)
- The planner runs one parse check and keeps the file's CRLF line endings: `src/plan_resolved_edit_symbol_on_tests.rs::plans_resolved_symbol_on_disk` (row: found)

## apply_within_on

- A create writes the new file and tells Ting its path: `src/apply_within_on_tests.rs::applies_planned_write_on_disk` (row: create)
- A file that appeared after planning gives `FilesError::Exists` and stays unchanged. Ting is not told: `src/apply_within_on_tests.rs::applies_planned_write_on_disk` (row: appeared)
- If `changed` returns an error, the file is still written with the note `Code Chi Ting was not told of the change: <error>` and `ting_told` false: `src/apply_within_on_tests.rs::applies_planned_write_on_disk` (row: changed error)
- If Ting lacks part A, the write succeeds, the parse note and the not-told note are joined, and `changed` is not called: `src/apply_within_on_tests.rs::applies_planned_write_on_disk` (row: no part A)
- If Ting refuses the path, the file is still written with `Ting refused <path>: <reason>` in the note and `ting_told` false: `src/apply_within_on_tests.rs::applies_planned_write_on_disk` (row: refused)
- A path outside the walls gives `Refused` with `outside the zone walls: <path>`: `src/apply_within_on_tests.rs::applies_planned_write_on_disk` (row: outside walls)
- A link outside the root gives `Refused` with `outside the repository root: <path>` and leaves the link and its target unchanged: `src/apply_within_on_tests.rs::applies_planned_write_on_disk` (row: link outside root)
- The write keeps the file's CRLF line endings: `src/apply_within_on_tests.rs::applies_planned_write_on_disk` (row: crlf)
- A write refusal writes nothing and never tells Ting of a change: `src/apply_within_on_tests.rs::applies_planned_write_on_disk` (row: every refusal row)

## resolve_edit_symbol

- Resolving never tells Ting of a change: `src/resolve_edit_symbol_tests.rs::resolves_the_edit_path_or_returns_the_refusal` (row: found, not found)

## join_notes

- No notes give `None`: `src/join_notes_tests.rs::joins_notes_in_order` (row: none)
- One note stands alone: `src/join_notes_tests.rs::joins_notes_in_order` (row: one)
- Notes keep their order with `; ` between them: `src/join_notes_tests.rs::joins_notes_in_order` (row: two, three)

## newlines_before

- Only LF bytes before the offset count: `src/newlines_before_tests.rs::counts_lf_bytes_before_the_offset` (row: middle excludes the newline at the offset)
- CRLF counts once: `src/newlines_before_tests.rs::counts_lf_bytes_before_the_offset` (row: crlf)

## plan_skeleton

- A stale guard stops the draft: `src/plan_skeleton_tests.rs::guards_then_drafts_then_checks_and_assembles` (row: guard)
- A draft refusal takes precedence over a parse error: `src/plan_skeleton_tests.rs::guards_then_drafts_then_checks_and_assembles` (row: draft)
- A parse error stops the plan: `src/plan_skeleton_tests.rs::guards_then_drafts_then_checks_and_assembles` (row: parse)
- The plan includes the entry, draft bytes, old character count, create flag and skipped-check note: `src/plan_skeleton_tests.rs::guards_then_drafts_then_checks_and_assembles` (row: entry)

## pass_guard

- `Proceed` passes: `src/pass_guard_tests.rs::passes_or_returns_the_guard_outcome_and_reason` (row: proceed)
- A stale guard keeps its reason and gives `StaleHash`: `src/pass_guard_tests.rs::passes_or_returns_the_guard_outcome_and_reason` (row: stale)
- A refused guard keeps its reason and gives `FileExists`: `src/pass_guard_tests.rs::passes_or_returns_the_guard_outcome_and_reason` (row: refused)

## parse_gate

- A syntax error gives `ParseError` with the first error's location: `src/parse_gate_tests.rs::parse_gate_refuses_what_would_not_parse_and_notes_a_check_not_run` (row: first error, column as ting gives it)
- An answer from another folder's index gives `OtherFolderIndex`: `src/parse_gate_tests.rs::parse_gate_refuses_what_would_not_parse_and_notes_a_check_not_run` (row: answered from another folder's index)
- Parses gives no note; Unsupported gives "the parse check was not run: <reason>": `src/parse_gate_tests.rs::parse_gate_refuses_what_would_not_parse_and_notes_a_check_not_run` (rows: parses, unsupported)

## plan_edit_file

- A missing file without a base hash gives `FileMissing`: `src/plan_edit_file_tests.rs::plan_edit_file_guards_then_matches_in_the_files_own_line_ending` (row: missing file)
- Invalid UTF-8 gives `NotUtf8`: `src/plan_edit_file_tests.rs::plan_edit_file_guards_then_matches_in_the_files_own_line_ending` (row: not utf-8)
- An empty `old_string` gives `OldTextEmpty`: `src/plan_edit_file_tests.rs::plan_edit_file_guards_then_matches_in_the_files_own_line_ending` (row: empty old_string)
- No match gives `OldTextNotFound`: `src/plan_edit_file_tests.rs::plan_edit_file_guards_then_matches_in_the_files_own_line_ending` (row: not found)
- Multiple matches without `replace_all` give `OldTextAmbiguous`: `src/plan_edit_file_tests.rs::plan_edit_file_guards_then_matches_in_the_files_own_line_ending` (row: ambiguous)

## plan_found_symbol

- A missing file without a base hash gives `Stale`, `FileMissing`: `src/plan_found_symbol_tests.rs::plan_found_symbol_guards_then_replaces_the_span` (row: missing file)
- A mismatch with Ting's hash gives `IndexBehind`: `src/plan_found_symbol_tests.rs::plan_found_symbol_guards_then_replaces_the_span` (row: ting hash differs)
- Invalid UTF-8 gives `NotUtf8`: `src/plan_found_symbol_tests.rs::plan_found_symbol_guards_then_replaces_the_span` (row: not utf-8)
- A mismatch with `old_source` gives `OldSourceNotFound`: `src/plan_found_symbol_tests.rs::plan_found_symbol_guards_then_replaces_the_span` (row: old_source differs)
- A wrong start line or a span beyond the file gives `SpanStale`: `src/plan_found_symbol_tests.rs::plan_found_symbol_guards_then_replaces_the_span` (row: wrong start_line, span past the end)

## resolve_symbol

- Multiple matches give `SymbolAmbiguous` and keep both candidates even for one id: `src/resolve_symbol_tests.rs::resolve_symbol_maps_each_ting_answer` (row: ambiguous, one id twice)
- No match gives `SymbolNotFound`: `src/resolve_symbol_tests.rs::resolve_symbol_maps_each_ting_answer` (row: not found)
- A stale index gives `IndexBehind`: `src/resolve_symbol_tests.rs::resolve_symbol_maps_each_ting_answer` (row: stale)
- Another folder's index gives `OtherFolderIndex`: `src/resolve_symbol_tests.rs::resolve_symbol_maps_each_ting_answer` (row: outside repo)
- A file Ting does not index gives `NotIndexed`, outcome `Unavailable` (exit 3), reason `<file> is not in Ting's index` and no candidates: `src/resolve_symbol_tests.rs::resolve_symbol_maps_each_ting_answer` (row: not indexed)
- Missing Ting, a failed call or an unreadable answer gives `TingUnavailable`: `src/resolve_symbol_tests.rs::resolve_symbol_maps_each_ting_answer` (row: not available, failed, unreadable)

## resolve_refusal

- A refused path gives `PathRefused` and no candidates: `src/resolve_refusal_tests.rs::resolve_refusal_answers_only_refused_paths` (row: refused)
- A disk error stays a disk error: `src/resolve_refusal_tests.rs::resolve_refusal_answers_only_refused_paths` (row: disk)

## cause_for_outcome

- `Stale` gives `StaleHash`: `src/cause_for_outcome_tests.rs::cause_for_each_outcome` (row: Stale)
- `Unavailable` gives `TingUnavailable`: `src/cause_for_outcome_tests.rs::cause_for_each_outcome` (row: Unavailable)
- Every other outcome gives `PathRefused`: `src/cause_for_outcome_tests.rs::cause_for_each_outcome` (row: Refused, Written, Planned)

## FileRefusal::caused

- The explicit `FileExists` cause survives a `Stale` outcome: `src/file_refusal_caused_tests.rs::caused_file_refusal_keeps_cause_outcome_and_reason` (row: single case)

## EditSymbolRefusal::caused

- The answer keeps `SymbolAmbiguous`, the outcome, reason and candidates: `src/edit_symbol_refusal_caused_tests.rs::caused_answer_keeps_cause_outcome_reason_and_candidates` (row: single case)

## EditSymbolRefusal::from

- Conversion keeps `FileMissing`, the outcome and reason and adds no candidates: `src/edit_symbol_refusal_from_file_refusal_tests.rs::file_refusal_becomes_an_answer_without_candidates` (row: single case)
