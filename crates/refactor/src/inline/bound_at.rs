use super::form::Form;

pub(super) fn bound_at(forms: &[Form], name: &str, at: usize) -> bool {
    forms.iter().any(|form| {
        form.names.iter().any(|binding| binding == name)
            && form.scopes.iter().any(|scope| scope.contains(&at))
    })
}
