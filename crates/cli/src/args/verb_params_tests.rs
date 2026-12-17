// codechi:test zit
use super::{ParamKind, Verb};

const T: ParamKind = ParamKind::Text;
const F: ParamKind = ParamKind::Flag;

/// One expected param: (name, kind, required, positional).
type Row = (&'static str, ParamKind, bool, bool);

#[test]
fn params_lists_each_verbs_arguments_in_order() {
    // Written out from the surface spec's table of arguments.
    let rows: [(Verb, &[Row]); 10] = [
        (
            Verb::Edit,
            &[("symbol", T, true, true), ("old_source", T, true, false), ("new_source", T, true, false), ("base_hash", T, false, false)],
        ),
        (
            Verb::EditFile,
            &[
                ("path", T, true, true),
                ("old_string", T, true, false),
                ("new_string", T, true, false),
                ("replace_all", F, false, false),
                ("base_hash", T, false, false),
            ],
        ),
        (Verb::Write, &[("path", T, true, true), ("content", T, true, false), ("base_hash", T, false, false)]),
        (Verb::Rename, &[("symbol", T, true, true), ("new_name", T, true, true)]),
        (Verb::Move, &[("symbol", T, true, true), ("target_path", T, true, true)]),
        (Verb::Inline, &[("symbol", T, true, true), ("delete", F, false, false)]),
        (
            Verb::Delete,
            &[
                ("symbol", T, true, true),
                ("cascade", ParamKind::Choice(&["off", "preview", "apply"]), false, false),
                ("allow_test_callers", F, false, false),
            ],
        ),
        (Verb::Batch, &[("items", ParamKind::Items, true, false)]),
        (Verb::Undo, &[("batch_id", T, true, true)]),
        (Verb::Stats, &[("since", T, false, false)]),
    ];
    for (verb, expected) in rows {
        let got: Vec<_> = verb.params().iter().map(|p| (p.name, p.kind, p.required, p.positional)).collect();
        assert_eq!(got, expected, "{verb:?}");
    }
    let write_base_hash = Verb::Write.params()[2].about;
    assert!(write_base_hash.contains("`absent`"), "{write_base_hash}");
}
