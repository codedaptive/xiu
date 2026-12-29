// codechi:test zut
use crate::word_char;

#[test]
fn word_char_classifies_unicode_alphanumerics_and_underscore_not_identifier_bytes() {
    for (c, expected) in [
        ('a', true),
        ('Z', true),
        ('7', true),
        ('_', true),
        ('é', true),
        ('β', true),
        ('中', true),
        ('٣', true),
        (' ', false),
        ('\n', false),
        ('-', false),
        ('.', false),
        (':', false),
        ('$', false),
        ('#', false),
        ('!', false),
        ('\u{ff3f}', false),
        ('\u{203f}', false),
        ('\u{301}', false),
        ('\u{1f600}', false),
    ] {
        assert_eq!(word_char(c), expected, "{c:?}");
    }
}
