mod after_outer_attributes;
mod after_swift_attributes;
mod attribute_close;
mod attribute_line;
mod block_comment_close;
mod byte_column;
mod comment_end;
mod cut_symbol;
mod cut_symbol_refusal;
mod cut_symbol_refusal_placed;
mod delete;
mod dollar_language;
mod file_places;
mod file_rewrite;
mod has_whole_name;
mod identifier_byte;
mod imports;
mod inline;
mod language;
mod language_named;
mod lexeme;
mod lexeme_at;
mod lexeme_line_code;
mod line_comment_start;
mod line_count;
mod line_of;
mod lossy_column;
mod matches_whole_name;
mod move_plan;
mod name_byte;
mod order_places;
mod outer_attribute_line;
mod place;
mod place_span;
mod plan_refusal;
mod raw_lines;
mod refusal;
mod remove_refusal;
mod remove_refusal_display;
mod remove_symbol_lines;
mod removed_symbol;
mod rename_test_name;
mod rewrite_file;
mod rewrite_plan;
mod same_lines;
mod skip_literal;
mod symbol_cut;
mod symbol_line_range;
mod symbol_lines;
mod symbol_lines_refusal;
mod symbol_lines_refusal_display;
mod symbol_lines_refusal_line;
mod symbol_lines_refusal_placed;
mod symbol_lines_refusal_reason;
mod symbol_run;
mod symbol_text;
mod unclosed;
mod word_char;

pub use {
    after_outer_attributes::after_outer_attributes, byte_column::byte_column,
    cut_symbol::cut_symbol, cut_symbol_refusal::CutSymbolRefusal, file_places::FilePlaces,
    file_rewrite::FileRewrite, line_count::line_count, lossy_column::lossy_column,
    place::Place, place_span::place_span,
    plan_refusal::PlanRefusal, refusal::Refusal, remove_refusal::RemoveRefusal,
    remove_symbol_lines::remove_symbol_lines, removed_symbol::RemovedSymbol,
    rewrite_file::rewrite_file, rewrite_plan::rewrite_plan, same_lines::same_lines,
    symbol_cut::SymbolCut, symbol_line_range::SymbolLineRange, symbol_lines::symbol_lines,
    symbol_lines_refusal::SymbolLinesRefusal, symbol_text::symbol_text,
};
pub(crate) use after_swift_attributes::after_swift_attributes;
pub(crate) use word_char::word_char;
pub use delete::{
    Caller, CallerKind, CascadeMode, CascadeOutcome, Decision, ReachAnswers, Reachability, decide_delete,
    delete_cascade, shift_members,
};
pub(crate) use imports::spelled;
pub use imports::{
    ImportEdit, ImportRefusal, ModuleCrates, ModulePath, ReferenceSite, TargetFacts, TargetFile,
    TargetRefusal, TsOptions, TsPolicy, import_edits, plan_target_file,
};
pub use inline::{
    CallPlace, DefinitionLines, InlineFile, InlineRefusal, InlineRefusalKind,
    InlineRequest, InlineRewrite, plan_inline,
};
pub use move_plan::{
    MoveInput, MoveOutcome, MoveRefusal, MoveRefusalKind, MoveWrite, has_swift_name_token,
    has_swift_whole_name, plan_move, plan_move_swift, plan_move_ts,
};

#[cfg(test)] mod after_outer_attributes_tests;
#[cfg(test)] mod after_swift_attributes_tests;
#[cfg(test)] mod attribute_close_tests;
#[cfg(test)] mod block_comment_close_tests;
#[cfg(test)] mod byte_column_tests;
#[cfg(test)] mod comment_end_tests;
#[cfg(test)] mod cut_symbol_refusal_placed_tests;
#[cfg(test)] mod cut_symbol_tests;
#[cfg(test)] mod dollar_language_tests;
#[cfg(test)] mod has_whole_name_tests;
#[cfg(test)] mod identifier_byte_tests;
#[cfg(test)] mod language_named_tests;
#[cfg(test)] mod lexeme_at_tests;
#[cfg(test)] mod lexeme_line_code_tests;
#[cfg(test)] mod line_comment_start_tests;
#[cfg(test)] mod line_count_tests;
#[cfg(test)] mod line_of_tests;
#[cfg(test)] mod lossy_column_tests;
#[cfg(test)] mod matches_whole_name_tests;
#[cfg(test)] mod name_byte_tests;
#[cfg(test)] mod order_places_tests;
#[cfg(test)] mod outer_attribute_line_tests;
#[cfg(test)] mod place_span_tests;
#[cfg(test)] mod remove_refusal_display_tests;
#[cfg(test)] mod remove_symbol_lines_tests;
#[cfg(test)] mod rename_test_name_tests;
#[cfg(test)] mod rewrite_file_tests;
#[cfg(test)] mod rewrite_plan_tests;
#[cfg(test)] mod same_lines_tests;
#[cfg(test)] mod skip_literal_tests;
#[cfg(test)] mod symbol_lines_refusal_display_tests;
#[cfg(test)] mod symbol_lines_refusal_line_tests;
#[cfg(test)] mod symbol_lines_refusal_placed_tests;
#[cfg(test)] mod symbol_lines_refusal_reason_tests;
#[cfg(test)] mod symbol_lines_tests;
#[cfg(test)] mod symbol_text_tests;
#[cfg(test)] mod word_char_tests;
