use super::scratch::Scratch;

pub fn python_fixture(s: &Scratch, existing: bool) {
    s.write("source.py", b"from math import sqrt\n\ndef get():\n    return sqrt(4)\n");
    s.write("test_consumer.py", b"from source import get\n\ndef test_get():\n    assert get() == 2\n");
    s.write("consumer2.py", b"from source import get\n\nresult = get()\n");
    if existing { s.write("target.py", b"value = 1\n"); }
}
