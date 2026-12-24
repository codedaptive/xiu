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
mod file_places;
mod file_rewrite;
mod has_whole_name;
mod identifier_byte;
mod imports;
mod inline;
mod language;
mod lexeme;
mod lexeme_at;
mod lexeme_line_code;
mod line_comment_start;
mod line_of;
mod lossy_column;
mod matches_whole_name;
mod move_plan;
mod order_places;
mod outer_attribute_line;
mod place;
mod place_span;
mod plan_refusal;
mod refusal;
mod remove_refusal;
mod remove_refusal_display;
mod remove_symbol_lines;
mod removed_symbol;
mod rename_test_name;
mod rewrite_file;
mod rewrite_plan;
mod rust_line_code;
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

pub use after_outer_attributes::after_outer_attributes;
pub(crate) use after_swift_attributes::after_swift_attributes;
pub use byte_column::byte_column;
pub use cut_symbol::cut_symbol;
pub use cut_symbol_refusal::CutSymbolRefusal;
pub use delete::{
    Caller, CallerKind, CascadeMode, CascadeOutcome, Decision, ReachAnswers, Reachability, decide_delete,
    delete_cascade, shift_members,
};
pub use file_places::FilePlaces;
pub use file_rewrite::FileRewrite;
pub(crate) use imports::spelled;
pub use imports::{
    ImportEdit, ImportRefusal, ModuleCrates, ModulePath, ReferenceSite, TargetFacts, TargetFile,
    TargetRefusal, import_edits, plan_target_file,
};
pub use inline::{
    CallPlace, DefinitionLines, InlineFile, InlineRefusal, InlineRefusalKind,
    InlineRequest, InlineRewrite, plan_inline,
};
pub use lossy_column::lossy_column;
pub use move_plan::{MoveInput, MoveOutcome, MoveRefusal, MoveRefusalKind, MoveWrite, plan_move};
pub use place::Place;
pub use place_span::place_span;
pub use plan_refusal::PlanRefusal;
pub use refusal::Refusal;
pub use remove_refusal::RemoveRefusal;
pub use remove_symbol_lines::remove_symbol_lines;
pub use removed_symbol::RemovedSymbol;
pub use rewrite_file::rewrite_file;
pub use rewrite_plan::rewrite_plan;
pub use same_lines::same_lines;
pub use symbol_cut::SymbolCut;
pub use symbol_line_range::SymbolLineRange;
pub use symbol_lines::symbol_lines;
pub use symbol_lines_refusal::SymbolLinesRefusal;
pub use symbol_text::symbol_text;

#[cfg(test)]
mod after_outer_attributes_tests;
#[cfg(test)]
mod after_swift_attributes_tests;
#[cfg(test)]
mod attribute_close_tests;
#[cfg(test)]
mod block_comment_close_tests;
#[cfg(test)]
mod byte_column_tests;
#[cfg(test)]
mod comment_end_tests;
#[cfg(test)]
mod cut_symbol_refusal_placed_tests;
#[cfg(test)]
mod cut_symbol_tests;
#[cfg(test)]
mod has_whole_name_tests;
#[cfg(test)]
mod identifier_byte_tests;
#[cfg(test)]
mod lexeme_at_tests;
#[cfg(test)]
mod lexeme_line_code_tests;
#[cfg(test)]
mod line_comment_start_tests;
#[cfg(test)]
mod line_of_tests;
#[cfg(test)]
mod lossy_column_tests;
#[cfg(test)]
mod matches_whole_name_tests;
#[cfg(test)]
mod order_places_tests;
#[cfg(test)]
mod outer_attribute_line_tests;
#[cfg(test)]
mod place_span_tests;
#[cfg(test)]
mod remove_refusal_display_tests;
#[cfg(test)]
mod remove_symbol_lines_tests;
#[cfg(test)]
mod rename_test_name_tests;
#[cfg(test)]
mod rewrite_file_tests;
#[cfg(test)]
mod rewrite_plan_tests;
#[cfg(test)]
mod rust_line_code_tests;
#[cfg(test)]
mod same_lines_tests;
#[cfg(test)]
mod skip_literal_tests;
#[cfg(test)]
mod symbol_lines_refusal_display_tests;
#[cfg(test)]
mod symbol_lines_refusal_line_tests;
#[cfg(test)]
mod symbol_lines_refusal_placed_tests;
#[cfg(test)]
mod symbol_lines_refusal_reason_tests;
#[cfg(test)]
mod symbol_lines_tests;
#[cfg(test)]
mod symbol_text_tests;
