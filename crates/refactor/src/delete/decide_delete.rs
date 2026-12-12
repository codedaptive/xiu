// Delete's refusal rule (SPEC-ting-xiu B2) as a pure function of Ting's B2 answer. An answer that contradicts
// itself is refused too: delete cannot be done safely on it (CHARTER always-true 4).
use crate::delete::caller::Caller;
use crate::delete::caller_kind::CallerKind;
use crate::delete::decision::Decision;
use crate::delete::reachability::Reachability;

/// Decides whether the symbol `answer` describes may be deleted; a refusal names its cause, and the caller when
/// there is one. `allow_test_callers` lets a symbol reached only by tests be deleted.
pub fn decide_delete(answer: &Reachability, allow_test_callers: bool) -> Decision {
    if answer.from_outside {
        return Decision::Refused("a caller is outside this repository, so it cannot be deleted safely".to_string());
    }
    let first = match (answer.reached, answer.by.first()) {
        (true, None) => {
            return Decision::Refused(
                "Ting reported it reached but named no caller, so it cannot be deleted safely".to_string(),
            );
        }
        (false, Some(first)) => {
            return Decision::Refused(format!(
                "Ting reported it not reached yet listed a caller, {}, so it cannot be deleted safely",
                place(first)
            ));
        }
        (false, None) => return Decision::Allowed,
        (true, Some(first)) => first,
    };
    if let Some(caller) = answer.by.iter().find(|caller| caller.kind != CallerKind::Test) {
        return Decision::Refused(format!("it is still reached by {}", place(caller)));
    }
    if allow_test_callers {
        return Decision::Allowed;
    }
    Decision::Refused(format!(
        "only tests reach it, such as {}; allow_test_callers deletes it anyway",
        place(first)
    ))
}

/// Names a caller as `<id> at <file>:<line>`.
fn place(caller: &Caller) -> String {
    format!("{} at {}:{}", caller.id, caller.file, caller.line)
}
