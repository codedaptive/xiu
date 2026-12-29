use super::move_input_tests::{input, source};
use super::{module, MoveOutcome, MoveRefusal};
use crate::ModulePath;

#[test]
fn module_rows() {
    let symbol = source();
    let mut facts = input(&symbol);
    facts.modules.get_mut("a.rs").unwrap().module_path = None;
    let refused = |reason: &str| Err(MoveRefusal {
        outcome: MoveOutcome::Refused, kind: None, policy: None, reason: reason.into(),
    });
    for (name, path, expected) in [
        ("selected key", "b.rs", Ok(ModulePath("crate::b".into()))),
        ("absent key", "missing.rs", refused("missing.rs: no module path")),
        ("module path None", "a.rs", refused("a.rs: no module path")),
    ] {
        assert_eq!(module(&facts, path), expected, "{name}");
    }
}
