use super::{ParamKind, Verb};

const T: ParamKind = ParamKind::Text;
const F: ParamKind = ParamKind::Flag;

/// One expected param: (name, kind, required, positional).
type Row = (&'static str, ParamKind, bool, bool);

#[test]
fn params_lists_each_verbs_arguments_in_order() {
    // Written out from the contract's table.
    let rows: [(Verb, &[Row]); 9] = [
        (
            Verb::Edit,
            &[("symbol", T, true, false), ("old_source", T, true, false), ("new_source", T, true, false), ("base_hash", T, false, false)],
        ),
        (
            Verb::EditFile,
            &[
                ("path", T, true, false),
                ("old_string", T, true, false),
                ("new_string", T, true, false),
                ("replace_all", F, false, false),
                ("base_hash", T, false, false),
            ],
        ),
        (Verb::Write, &[("path", T, true, false), ("content", T, true, false), ("base_hash", T, false, false)]),
        (Verb::Rename, &[("symbol", T, true, false), ("new_name", T, true, false)]),
        (Verb::Move, &[("symbol", T, true, false), ("target_path", T, true, false)]),
        (Verb::Inline, &[("symbol", T, true, false), ("delete", F, false, false)]),
        (
            Verb::Delete,
            &[
                ("symbol", T, true, false),
                ("cascade", ParamKind::Choice(&["off", "preview", "apply"]), false, false),
                ("allow_test_callers", F, false, false),
            ],
        ),
        (Verb::Batch, &[("items", ParamKind::Items, true, false)]),
        (Verb::Undo, &[("batch_id", T, true, true)]),
    ];
    for (verb, expected) in rows {
        let got: Vec<_> = verb.params().iter().map(|p| (p.name, p.kind, p.required, p.positional)).collect();
        assert_eq!(got, expected, "{verb:?}");
    }
    let write_base_hash = Verb::Write.params()[2].about;
    assert!(write_base_hash.contains("`absent`"), "{write_base_hash}");
}
