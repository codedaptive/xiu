use crate::char_count::char_count;
use crate::parse_gate::parse_gate;
use crate::pass_guard::pass_guard;
use crate::{check_base_hash, plan_symbol_edit, BaseHash, EditSymbolRefusal, EditSymbolRequest, FileEntry};
use crate::{Outcome, PlannedWrite, SymbolRefusal, TingClient};
use std::path::Path;
use ting::FoundSymbol;

pub(crate) fn plan_found_symbol(
    repo: &Path,
    request: &EditSymbolRequest,
    found: &FoundSymbol,
    current: Option<&[u8]>,
    ting: &dyn TingClient,
) -> Result<PlannedWrite, EditSymbolRefusal> {
    let place = &found.place;
    let path = place.file.as_str();
    let current_hash = current.map(files::hash_bytes);
    let base_hash = request.base_hash.clone().map(BaseHash::Hash);
    pass_guard(check_base_hash(base_hash.as_ref(), current_hash.as_deref())).map_err(EditSymbolRefusal::from)?;
    let (Some(bytes), Some(old_hash)) = (current, current_hash) else {
        return Err(refusal(
            Outcome::Stale,
            format!("Code Chi Ting read {path} at hash {}, but it no longer exists on disk.", place.hash),
        ));
    };
    if old_hash != place.hash {
        return Err(refusal(
            Outcome::Stale,
            format!("Code Chi Ting read {path} at hash {}, but its hash on disk is {old_hash}.", place.hash),
        ));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| {
        refusal(Outcome::Refused, format!("{path} is not UTF-8 text, so edit cannot match the symbol's text in it."))
    })?;
    let eol = files::detect_eol(text);
    let plan = plan_symbol_edit(
        text,
        usize::try_from(place.start_line).unwrap_or(usize::MAX),
        usize::try_from(place.start_byte).unwrap_or(usize::MAX),
        usize::try_from(place.end_byte).unwrap_or(usize::MAX),
        &files::to_eol(&request.old_source, eol),
        &files::to_eol(&request.new_source, eol),
    )
    .map_err(|why| {
        let outcome = if why == SymbolRefusal::OldSourceNotFound { Outcome::Refused } else { Outcome::Stale };
        refusal(outcome, why.to_string())
    })?;
    let new_bytes = plan.new_text.into_bytes();
    let note = parse_gate(ting, repo, path, &new_bytes).map_err(EditSymbolRefusal::from)?;
    Ok(PlannedWrite {
        entry: FileEntry {
            path: path.to_string(),
            old_hash: Some(old_hash),
            new_hash: Some(files::hash_bytes(&new_bytes)),
            lines_changed: plan.lines_changed,
            eol,
        },
        bytes: new_bytes,
        old_chars: char_count(current),
        create: false,
        note,
    })
}

fn refusal(outcome: Outcome, reason: String) -> EditSymbolRefusal {
    EditSymbolRefusal::answer(outcome, reason, Vec::new())
}
