mod bind_args;
mod bound_names;
mod call_place;
mod call_text;
mod captured_name;
mod check_names;
mod definition_lines;
mod free_identifiers;
mod inline_body;
mod inline_file;
mod inline_param;
mod inline_refusal;
mod inline_refusal_kind;
mod inline_refusal_reason;
mod inline_refusal_reason_display;
mod inline_request;
mod inline_rewrite;
mod inline_verdict;
mod is_atomic;
mod known_name;
mod language;
mod match_line_endings;
mod place_dependent_name;
mod plan_inline;
mod python_bound_names;
mod read_body;
mod read_call;
mod rewrite_inline_file;
mod rust_bound_names;
mod rust_candidate;
mod rust_item;
mod rust_stop;
mod scan_args;
mod scan_bound_names;
mod shadowed_name;
mod side_effects_reason;
mod skip_literal;
mod substitute;

pub use call_place::CallPlace;
pub use definition_lines::DefinitionLines;
pub use inline_file::InlineFile;
pub use inline_param::InlineParam;
pub use inline_refusal::InlineRefusal;
pub use inline_refusal_kind::InlineRefusalKind;
pub use inline_refusal_reason::InlineRefusalReason;
pub use inline_request::InlineRequest;
pub use inline_rewrite::InlineRewrite;
pub use inline_verdict::InlineVerdict;
pub(crate) use language::Language;
pub use plan_inline::plan_inline;
pub(crate) use skip_literal::skip_literal;

#[cfg(test)]
mod bind_args_tests;
#[cfg(test)]
mod bound_names_tests;
#[cfg(test)]
mod captured_name_tests;
#[cfg(test)]
mod check_names_tests;
#[cfg(test)]
mod free_identifiers_tests;
#[cfg(test)]
mod inline_refusal_reason_display_tests;
#[cfg(test)]
mod is_atomic_tests;
#[cfg(test)]
mod known_name_tests;
#[cfg(test)]
mod match_line_endings_tests;
#[cfg(test)]
mod place_dependent_name_tests;
#[cfg(test)]
mod plan_inline_tests;
#[cfg(test)]
mod python_bound_names_tests;
#[cfg(test)]
mod read_body_tests;
#[cfg(test)]
mod read_call_tests;
#[cfg(test)]
mod rewrite_inline_file_tests;
#[cfg(test)]
mod rust_bound_names_tests;
#[cfg(test)]
mod rust_candidate_tests;
#[cfg(test)]
mod rust_item_tests;
#[cfg(test)]
mod rust_stop_tests;
#[cfg(test)]
mod scan_args_tests;
#[cfg(test)]
mod scan_bound_names_tests;
#[cfg(test)]
mod shadowed_name_tests;
#[cfg(test)]
mod skip_literal_tests;
#[cfg(test)]
mod substitute_tests;
