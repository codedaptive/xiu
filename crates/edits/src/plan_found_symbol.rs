use crate::plan_draft::PlanDraft;
use crate::plan_skeleton::plan_skeleton;
use crate::{plan_symbol_edit, BaseHash, EditSymbolRefusal, EditSymbolRequest};
use crate::{Outcome, PlannedWrite, RefusalCause, SymbolRefusal, TingClient};
use std::path::Path;
use ting::FoundSymbol;

pub(crate) fn plan_found_symbol<T: TingClient + ?Sized>(
    repo: &Path,
    request: &EditSymbolRequest,
    found: &FoundSymbol,
    current: Option<&[u8]>,
    ting: &T,
) -> Result<PlannedWrite, EditSymbolRefusal> {
    let place = &found.place;
    let path = place.file.as_str();
    let base_hash = request.base_hash.clone().map(BaseHash::Hash);
    plan_skeleton(ting, repo, path, base_hash.as_ref(), current, |current_hash| {
        let (Some(bytes), Some(old_hash)) = (current, current_hash) else {
            return Err(refusal(
                RefusalCause::FileMissing,
                Outcome::Stale,
                format!("Code Chi Ting read {path} at hash {}, but it no longer exists on disk.", place.hash),
            ));
        };
        if old_hash != place.hash {
            return Err(refusal(
                RefusalCause::IndexBehind,
                Outcome::Stale,
                format!("Code Chi Ting read {path} at hash {}, but its hash on disk is {old_hash}.", place.hash),
            ));
        }
        let text = std::str::from_utf8(bytes).map_err(|_| {
            refusal(
                RefusalCause::NotUtf8,
                Outcome::Refused,
                format!("{path} is not UTF-8 text, so edit cannot match the symbol's text in it."),
            )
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
            let (cause, outcome) = match why {
                SymbolRefusal::OldSourceNotFound => (RefusalCause::OldSourceNotFound, Outcome::Refused),
                SymbolRefusal::SpanOutsideText | SymbolRefusal::SpanMismatch => (RefusalCause::SpanStale, Outcome::Stale),
            };
            refusal(cause, outcome, why.to_string())
        })?;
        Ok(PlanDraft { new_text: plan.new_text, lines_changed: plan.lines_changed, eol, create: false })
    })
}

fn refusal(cause: RefusalCause, outcome: Outcome, reason: String) -> EditSymbolRefusal {
    EditSymbolRefusal::caused(cause, outcome, reason, Vec::new())
}
