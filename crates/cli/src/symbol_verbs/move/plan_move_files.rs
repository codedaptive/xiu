use super::{changed_span, move_error, MoveAnswers, MoveFiles};
use crate::answer::{Answer, Outcome, RefusalKind};
use crate::savings::{read_savings_config, savings_paths};
use crate::symbol_verbs::SymbolWrite;
use files::{detect_eol, Eol};
use refactor::{MoveInput, MoveOutcome, MoveRefusal, MoveRefusalKind, MoveWrite, TsOptions};
use ting::ReferencesAnswer;

pub(super) fn plan_move_files(
    files: &MoveFiles<'_>, a: &MoveAnswers<'_>, refs: &ReferencesAnswer,
    env: &dyn Fn(&str) -> Option<String>,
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
        "typescript" | "tsx" => {
            let config = savings_paths(env)
                .map(|(path, _)| read_savings_config(files.disk, &path, &mut |_| {}))
                .unwrap_or_default();
            refactor::plan_move_ts(&input, refs, &TsOptions {
                read_config: &|path| super::read_ts_config(files.disk, files.repo, files.walls, path),
                allow_aliases: config.ts_allow_aliases.unwrap_or(true),
                allow_reexports: config.ts_allow_reexports.unwrap_or(true),
                allow_type_imports: config.ts_allow_type_imports.unwrap_or(true),
            }).map_err(|mut error| {
                if let Some(key) = ts_policy_key(&input, &error) {
                    error.reason = format!("{}; set {key} = true in ~/.config/ccxiu/config.toml", error.reason);
                }
                error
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

fn ts_policy_key(input: &MoveInput<'_>, error: &MoveRefusal) -> Option<&'static str> {
    if error.kind != Some(MoveRefusalKind::ImportRefused) { return None; }
    let (location, reason) = error.reason.rsplit_once(": ")?;
    if location != input.source.file || reason != "type import disabled" {
        let (file, line) = location.rsplit_once(": line ")?;
        if !input.importers.contains(file) || line.parse::<u32>().is_err() { return None; }
    }
    match reason {
        "re-export disabled" => Some("ts_allow_reexports"),
        "alias disabled" => Some("ts_allow_aliases"),
        "type import disabled" => Some("ts_allow_type_imports"),
        _ => None,
    }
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
