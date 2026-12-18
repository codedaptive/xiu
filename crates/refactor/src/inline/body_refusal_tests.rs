// codechi:test zut
use super::body_error::BodyError;
use super::body_refusal::body_refusal;

#[test]
fn body_refusal_rows() {
    for (name, error, expected) in [
        ("f", BodyError::Decorated, "a decorated definition"),
        (
            "f",
            BodyError::Unreadable("an empty body".into()),
            "the body of `f` is not one expression: an empty body",
        ),
        (
            "double",
            BodyError::Unreadable("a definition whose body cannot be read".into()),
            "the body of `double` is not one expression: a definition whose body cannot be read",
        ),
    ] {
        assert_eq!(body_refusal(name, error.clone()), expected, "{name:?} / {error:?}");
    }
}
