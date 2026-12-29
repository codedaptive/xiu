use super::{MoveInput, MoveRefusal, MoveWrite, import_changes, plan_move_swift, plan_with_imports};

pub fn plan_move(
    input: &MoveInput<'_>, refs: &ting::ReferencesAnswer,
) -> Result<Vec<MoveWrite>, MoveRefusal> {
    if input.language == "swift" {
        return plan_move_swift(input, refs, &[]);
    }
    plan_with_imports(input, refs, &[], |file| {
        let lines: Vec<_> = input.contents[file].lines().collect();
        import_changes(input, file, &input.imports[file], &lines)
    })
}
