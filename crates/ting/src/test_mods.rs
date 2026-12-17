// codechi:test zut
// Declares the crate's unit-test modules, each a sibling `<name>_tests.rs` of its source file,
// except part_b_tests.rs, which declares five of part B's.

#[path = "answers_with_tests.rs"]
mod answers_with_tests;
#[path = "available_with_tests.rs"]
mod available_with_tests;
#[path = "candidate_names_tests.rs"]
mod candidate_names_tests;
#[path = "ccting_args_tests.rs"]
mod ccting_args_tests;
#[path = "ccting_command_tests.rs"]
mod ccting_command_tests;
#[path = "changed_answer_tests.rs"]
mod changed_answer_tests;
#[path = "check_index_root_tests.rs"]
mod check_index_root_tests;
#[path = "classify_exit_tests.rs"]
mod classify_exit_tests;
#[path = "decide_tests.rs"]
mod decide_tests;
#[path = "find_on_path_tests.rs"]
mod find_on_path_tests;
#[path = "inline_verdict_try_from_tests.rs"]
mod inline_verdict_try_from_tests;
#[path = "listed_commands_tests.rs"]
mod listed_commands_tests;
#[path = "lists_part_tests.rs"]
mod lists_part_tests;
#[path = "parse_answer_tests.rs"]
mod parse_answer_tests;
#[path = "parse_imports_tests.rs"]
mod parse_imports_tests;
#[path = "parse_inline_check_tests.rs"]
mod parse_inline_check_tests;
#[path = "parse_module_path_tests.rs"]
mod parse_module_path_tests;
#[path = "parse_parse_check_tests.rs"]
mod parse_parse_check_tests;
#[path = "parse_symbol_tests.rs"]
mod parse_symbol_tests;
#[path = "parse_symbols_in_tests.rs"]
mod parse_symbols_in_tests;
#[path = "part_b_tests.rs"]
mod part_b_tests;
#[path = "part_commands_tests.rs"]
mod part_commands_tests;
#[path = "probe_args_tests.rs"]
mod probe_args_tests;
#[path = "read_output_tests.rs"]
mod read_output_tests;
#[path = "refusal_reason_from_tests.rs"]
mod refusal_reason_from_tests;
#[cfg(feature = "test-support")]
#[path = "teardown_with_tests.rs"]
mod teardown_with_tests;
#[path = "ting_error_display_tests.rs"]
mod ting_error_display_tests;
#[path = "wait_error_tests.rs"]
mod wait_error_tests;
