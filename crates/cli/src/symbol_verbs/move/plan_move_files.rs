use super::{changed_span, move_refusal, MoveAnswers, MoveFiles};
use crate::answer::Answer;
use crate::savings::{read_savings_config, savings_paths};
use crate::symbol_verbs::SymbolWrite;
use files::{detect_eol, Eol};
use refactor::{MoveInput, MoveWrite, TsOptions};
use ting::ReferencesAnswer;

pub(super) fn plan_move_files(
    files: &MoveFiles<'_>, a: &MoveAnswers<'_>, refs: &ReferencesAnswer,
    env: &dyn Fn(&str) -> Option<String>, ting: &dyn ting::Ting,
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
    let writes = match input.language {
        "swift" => refactor::plan_move_swift(&input, refs, &super::swift_move_evidence(files, a, ting)?),
        "typescript" | "tsx" => {
            let config = savings_paths(env)
                .map(|(path, _)| read_savings_config(files.disk, &path, &mut |_| {}))
                .unwrap_or_default();
            refactor::plan_move_ts(&input, refs, &TsOptions {
                read_config: &|path| super::read_ts_config(files.disk, files.repo, files.walls, path),
                allow_aliases: config.ts_allow_aliases.unwrap_or(true),
                allow_reexports: config.ts_allow_reexports.unwrap_or(true),
                allow_type_imports: config.ts_allow_type_imports.unwrap_or(true),
            })
        }
        _ => refactor::plan_move(&input, refs),
    }.map_err(move_refusal)?;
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
