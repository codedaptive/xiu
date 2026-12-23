use super::{changed_span, move_error, MoveAnswers, MoveFiles};
use crate::answer::{Answer, Outcome, RefusalKind};
use crate::symbol_verbs::SymbolWrite;
use files::{detect_eol, Eol};
use refactor::{MoveInput, MoveOutcome, MoveRefusal, MoveRefusalKind, MoveWrite};
use ting::ReferencesAnswer;

pub(super) fn plan_move_files(
    files: &MoveFiles, a: &MoveAnswers<'_>, refs: &ReferencesAnswer,
) -> Result<Vec<SymbolWrite>, Box<Answer>> {
    let contents = &files.contents;
    let input = MoveInput {
        source: a.source,
        target: a.target,
        language: a.language,
        importers: a.importers.clone(),
        modules: a.modules.clone(),
        imports: a.imports.clone(),
        symbols: a.symbols.clone(),
        contents: contents.clone(),
        separators: contents.iter().map(|(path, text)| {
            let separator = match detect_eol(text) { Eol::Lf => "\n", Eol::Crlf => "\r\n" };
            (path.clone(), separator.into())
        }).collect(),
        folder_has_init: files.folder_has_init,
        siblings_have_init: files.siblings_have_init,
        init_path: files.init_path.clone(),
    };
    let writes = refactor::plan_move(&input, refs).map_err(move_refusal)?;
    let eol = detect_eol(&contents[&a.source.file]);
    Ok(writes.into_iter().map(|MoveWrite { path, text }| {
        let original = contents.get(&path);
        let ending = original.map_or(eol, |s| detect_eol(s));
        let old = original.map_or("", String::as_str);
        let hash = original.map(|s| files::hash_bytes(s.as_bytes()));
        let chars = edits::char_count(Some(old.as_bytes()));
        let changed = changed_span(old, &text);
        (path, hash, chars, text.into_bytes(), changed, ending)
    }).collect())
}

fn move_refusal(error: MoveRefusal) -> Box<Answer> {
    let outcome = match error.outcome {
        MoveOutcome::Refused => Outcome::Refused,
        MoveOutcome::Unavailable => Outcome::Unavailable,
    };
    let mut answer = move_error(outcome, error.reason);
    answer.kind = error.kind.map(|kind| match kind {
        MoveRefusalKind::TargetRefused => RefusalKind::TargetRefused,
        MoveRefusalKind::ImportRefused => RefusalKind::ImportRefused,
    });
    answer
}
