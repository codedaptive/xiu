use crate::support::{ccxiu, Item, Scratch, TingIndex};

fn refused(title: &'static str, path: &str, source: &[u8], reasons: &[&str]) {
    let item = Item::with_ting("A22", title);
    if !item.runs() { return; }
    let s = Scratch::new("a22-inline");
    s.write(path, source);
    let s = TingIndex::init(s);
    let result = ccxiu(&s, "inline").positional("compute").run();
    assert_eq!(result.code, 1, "{}", result.describe());
    assert_eq!(s.read(path), source);
    for reason in reasons {
        assert!(result.stdout.contains(reason), "missing {reason}: {}", result.describe());
    }
}

#[test]
#[ignore]
fn a22_inline_rust_drop_order() {
    refused("inline refuses Rust guard lifetime changes", "lib.rs", b"\
fn compute(lock: &std::sync::Mutex<i32>) -> i32 {
    let guard = lock.lock().unwrap();
    *guard
}
fn caller(m: &std::sync::Mutex<i32>) -> i32 { compute(m) }
", &["defer"]);
}

#[test]
#[ignore]
fn a22_inline_python_finally() {
    refused("inline refuses Python finally", "sample.py", b"\
def compute(x):
    try:
        return x + 1
    finally:
        print(x)

def caller():
    return compute(1)
", &["defer"]);
}

#[test]
#[ignore]
fn a22_inline_thread() {
    refused("inline refuses thread creation", "lib.rs", b"\
fn compute() { std::thread::spawn(|| {}); }
fn caller() { compute(); }
", &["spawn"]);
}

#[test]
#[ignore]
fn a22_inline_python_global() {
    refused("inline refuses Python global capture", "sample.py", b"\
offset = 3

def compute(x):
    global offset
    return x + offset

def caller():
    return compute(1)
", &["captures"]);
}

#[test]
#[ignore]
fn a22_inline_multiple_values() {
    refused("inline refuses multiple return values", "sample.py", b"\
def compute(x):
    return x, x + 1

def caller():
    return compute(1)
", &["multi-return"]);
}

#[test]
#[ignore]
fn a22_inline_side_effect_argument() {
    refused("inline identifies the call with side effects", "sample.py", b"\
def compute(x):
    return x + x

def caller(values):
    first = compute(1)
    return first + compute(values.pop())
", &["has side effects", "sample.py line 6"]);
}
